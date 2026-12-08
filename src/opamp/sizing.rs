use super::{bound_project, native, simulate, Design, DESIGN};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SizingConstraints {
    pub min_gain_db: f64,
    pub min_ugf_hz: f64,
    pub max_idd_a: f64,
    pub min_vout_v: f64,
    pub max_vout_v: f64,
}

impl SizingConstraints {
    fn validate(self, vdd: f64) -> Result<(), String> {
        if !self.min_gain_db.is_finite()
            || !self.min_ugf_hz.is_finite()
            || self.min_ugf_hz <= 0.0
            || !self.max_idd_a.is_finite()
            || self.max_idd_a <= 0.0
            || !self.min_vout_v.is_finite()
            || !self.max_vout_v.is_finite()
            || self.min_vout_v < 0.0
            || self.max_vout_v > vdd
            || self.min_vout_v > self.max_vout_v
        {
            return Err("Invalid sizing constraints: use finite limits, positive UGF and IDD, and a Vout interval within the supply rails".into());
        }
        Ok(())
    }
}

#[derive(Default)]
struct Shortfall {
    gain: f64,
    ugf: f64,
    current: f64,
    vout_low: f64,
    vout_high: f64,
}

impl Shortfall {
    fn measure(value: &Value, spec: SizingConstraints) -> Result<Self, String> {
        let gain = value["ac"]["gain_at_start_db"]
            .as_f64()
            .ok_or("Missing 1 Hz differential gain")?;
        let ugf = value["ac"]["unity_gain_hz"].as_f64().unwrap_or(0.0);
        let current = value["dc"]["supply_current_a"]
            .as_f64()
            .filter(|current| *current > 0.0)
            .ok_or("Missing positive VDD supply current")?;
        let vout = value["dc"]["node_voltages_v"]["vout"]
            .as_f64()
            .ok_or("Missing Vout DC voltage")?;
        Ok(Self {
            gain: (spec.min_gain_db - gain).max(0.0) / 6.0,
            ugf: ((spec.min_ugf_hz - ugf) / spec.min_ugf_hz).max(0.0),
            current: ((current - spec.max_idd_a) / spec.max_idd_a).max(0.0),
            vout_low: (spec.min_vout_v - vout).max(0.0) / 0.1,
            vout_high: (vout - spec.max_vout_v).max(0.0) / 0.1,
        })
    }

    fn score(&self) -> f64 {
        self.gain + self.ugf + self.current + self.vout_low + self.vout_high
    }

    fn violations(&self) -> Vec<&'static str> {
        [
            (self.gain, "gain_below_minimum"),
            (self.ugf, "ugf_below_minimum_or_crossing_missing"),
            (self.current, "idd_above_maximum"),
            (self.vout_low, "vout_below_minimum"),
            (self.vout_high, "vout_above_maximum"),
        ]
        .into_iter()
        .filter_map(|(distance, name)| (distance > 0.0).then_some(name))
        .collect()
    }
}

// Width and length in nm for the input pair, mirror load and tail device.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Dimensions([u32; 5]);

impl Dimensions {
    fn from_baseline(design: &Design) -> Result<Self, String> {
        let dimension = |name: &str, length: bool| {
            design
                .instances
                .iter()
                .find(|mos| mos.name == name)
                .map(|mos| if length { mos.l_um } else { mos.w_um })
                .map(|um| (1000.0 * um).round() as u32)
                .ok_or_else(|| format!("Missing {name} from sizing baseline"))
        };
        Ok(Self([
            dimension("MN1", false)?,
            dimension("MN1", true)?,
            dimension("MP1", false)?,
            dimension("MP1", true)?,
            dimension("MNTAIL", false)?,
        ]))
    }

    fn apply(self, baseline: &Design) -> Design {
        let mut candidate = baseline.clone();
        let [nw, nl, pw, pl, tw] = self.0.map(|nm| f64::from(nm) / 1000.0);
        for mos in &mut candidate.instances {
            match mos.name.as_str() {
                "MN1" | "MN2" => (mos.w_um, mos.l_um) = (nw, nl),
                "MP1" | "MP2" => (mos.w_um, mos.l_um) = (pw, pl),
                "MNTAIL" => mos.w_um = tw,
                _ => {}
            }
        }
        candidate
    }

    fn scaled(self, direction: [i32; 5], step: f64) -> Self {
        // Keep the search inside the n12ll/p12ll model bounds.
        let bounds = [
            (2_000, 24_000),
            (250, 1_500),
            (3_000, 24_000),
            (250, 1_500),
            (2_000, 16_000),
        ];
        Self(std::array::from_fn(|i| {
            let (min, max) = bounds[i];
            let nm = f64::from(self.0[i]) * step.powi(direction[i]);
            ((nm / 5.0).round() as u32 * 5).clamp(min, max)
        }))
    }
}

fn propose(
    best: Dimensions,
    needs: &Shortfall,
    visited: &HashSet<Dimensions>,
) -> Option<(Dimensions, &'static str)> {
    let longer_both = (
        [1, 1, 1, 1, 0],
        "lengthen both matched pairs while scaling widths",
    );
    let longer_input = (
        [1, 1, 0, 0, 0],
        "lengthen the input pair while scaling its widths",
    );
    let longer_load = (
        [0, 0, 1, 1, 0],
        "lengthen the active load while scaling its widths",
    );
    let more_gm = (
        [1, 0, 0, 0, 0],
        "widen the input pair at fixed channel length",
    );
    let less_tail = ([0, 0, 0, 0, -1], "reduce the tail mirror width and current");
    let more_tail = (
        [0, 0, 0, 0, 1],
        "increase the tail mirror width and current",
    );
    let raise_output = ([0, 0, 1, 0, 0], "widen the PMOS load to raise Vout");
    let lower_output = ([0, 0, -1, 0, 0], "narrow the PMOS load to lower Vout");
    let lower_cap = (
        [0, 0, -1, -1, 0],
        "shorten and narrow the PMOS load at nominally fixed W/L",
    );

    let mut moves = Vec::new();
    if needs.current > 0.0 {
        moves.push(less_tail);
    }
    if needs.vout_low > 0.0 {
        moves.push(raise_output);
    }
    if needs.vout_high > 0.0 {
        moves.push(lower_output);
    }
    if needs.ugf > 0.0 {
        moves.extend([more_gm, more_tail, lower_cap]);
    }
    if needs.gain > 0.0 {
        moves.extend([longer_both, longer_input, longer_load]);
    }
    moves.extend([
        longer_both,
        longer_load,
        longer_input,
        more_gm,
        more_tail,
        less_tail,
        raise_output,
        lower_output,
        lower_cap,
    ]);

    for step in [1.35, 1.15, 1.07, 1.5, 1.025] {
        for &(direction, reason) in &moves {
            let trial = best.scaled(direction, step);
            if !visited.contains(&trial) {
                return Some((trial, reason));
            }
        }
    }
    None
}

/// Size the bundled op amp against the supplied TT limits using measured DC and AC.
pub fn size(
    ssh: Option<&str>,
    project: Option<&str>,
    native_oa: bool,
    max_trials: usize,
    constraints: SizingConstraints,
) -> Result<Value, String> {
    if !(1..=32).contains(&max_trials) {
        return Err("Sizing trial budget must be between 1 and 32 (including the baseline)".into());
    }
    let project = bound_project(ssh, project, native_oa)?;
    let baseline: Design = serde_json::from_str(DESIGN).map_err(|err| err.to_string())?;
    constraints.validate(baseline.testbench.vdd_v)?;
    let initial = Dimensions::from_baseline(&baseline)?;
    let mut candidates = Vec::new();
    let mut visited = HashSet::new();
    let mut best = None;
    let mut best_dimensions = initial;
    let mut best_needs = Shortfall::default();
    let mut termination = "budget_exhausted";
    let mut oa = None;

    for trial in 1..=max_trials {
        let Some((dimensions, adjustment)) = (if trial == 1 {
            Some((initial, "bundled baseline"))
        } else {
            propose(best_dimensions, &best_needs, &visited)
        }) else {
            termination = "search_space_exhausted";
            break;
        };
        visited.insert(dimensions);
        let design = dimensions.apply(&baseline);
        let definition = serde_json::to_string_pretty(&design).map_err(|err| err.to_string())?;
        let netlist = design.netlist()?;
        let mut candidate = json!({
            "trial": trial,
            "adjustment": adjustment,
            "instances": design.instances,
            "criteria_met": false,
        });
        match simulate(ssh, project, &design, &definition, &netlist, native_oa) {
            Ok((receipt, sources)) => {
                for field in [
                    "run_dir",
                    "evidence",
                    "measurements",
                    "host",
                    "spectre",
                    "model_file",
                ] {
                    candidate[field] = receipt[field].clone();
                }
                match Shortfall::measure(&receipt["measurements"], constraints) {
                    Ok(needs) => {
                        let passes = needs.score() == 0.0;
                        candidate["criteria_met"] = json!(passes);
                        candidate["violations"] = json!(needs.violations());
                        candidate["score"] = json!(needs.score());
                        if best.is_none() || needs.score() < best_needs.score() {
                            best = Some(candidates.len());
                            best_dimensions = dimensions;
                            best_needs = needs;
                        }
                        if passes {
                            termination = "criteria_met";
                            if native_oa {
                                let run = receipt["run_dir"]
                                    .as_str()
                                    .ok_or("Missing Spectre run path")?;
                                let mut result = native::verify_candidate(
                                    ssh,
                                    run,
                                    &design,
                                    &definition,
                                    &netlist,
                                    sources.as_deref(),
                                );
                                let checked = result["ok"] == true;
                                let mut verified = false;
                                if checked {
                                    match Shortfall::measure(&result["measurements"], constraints) {
                                        Ok(needs) => {
                                            verified = needs.score() == 0.0;
                                            result["violations"] = json!(needs.violations());
                                            let direct = &receipt["measurements"];
                                            let measured = &result["measurements"];
                                            let delta = |path: &str| {
                                                let oa = measured.pointer(path)?.as_f64()?;
                                                let original = direct.pointer(path)?.as_f64()?;
                                                Some(oa - original)
                                            };
                                            result["delta_vs_direct"] = json!({
                                                "gain_db": delta("/ac/gain_at_start_db"),
                                                "ugf_hz": delta("/ac/unity_gain_hz"),
                                                "idd_a": delta("/dc/supply_current_a"),
                                                "vout_v": delta("/dc/node_voltages_v/vout"),
                                            });
                                            if !verified {
                                                termination = "native_oa_criteria_unmet";
                                            }
                                        }
                                        Err(error) => {
                                            termination = "native_oa_failed";
                                            result["error"] = json!(error);
                                        }
                                    }
                                } else {
                                    termination = "native_oa_failed";
                                }
                                result["criteria_met"] = json!(verified);
                                result["ok"] = json!(verified);
                                oa = Some(result);
                            }
                        }
                    }
                    Err(reason) => candidate["error"] = json!(reason),
                }
            }
            Err(failure) => {
                candidate["error"] = json!(failure.reason);
                candidate["run_dir"] = json!(failure.run_dir);
                if failure.run_dir.is_none() {
                    termination = "spectre_unavailable";
                }
            }
        }
        candidates.push(candidate);
        if termination != "budget_exhausted" {
            break;
        }
    }
    let selected = best.map(|index| &candidates[index]).unwrap_or(&Value::Null);
    let criteria_met = termination == "criteria_met";
    let mut result = json!({
        "ok": criteria_met,
        "criteria_met": criteria_met,
        "direct_criteria_met": selected["criteria_met"] == true,
        "termination": termination,
        "constraints": constraints,
        "conditions": baseline.testbench,
        "pdk_library": baseline.pdk_library,
        "corner": baseline.corner,
        "max_trials": max_trials,
        "trials": candidates.len(),
        "selected_trial": selected["trial"],
        "run_dir": selected["run_dir"],
        "measurements": selected["measurements"],
        "evidence": selected["evidence"],
        "candidates": candidates,
    });
    if let Some(oa) = oa {
        result["native_oa"] = oa;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_unity_crossing_cannot_pass_at_other_inclusive_limits() {
        let spec = SizingConstraints {
            min_gain_db: 38.0,
            min_ugf_hz: 45e6,
            max_idd_a: 85e-6,
            min_vout_v: 0.5,
            max_vout_v: 0.8,
        };
        let mut metrics = json!({
            "ac": {"gain_at_start_db": 38.0, "unity_gain_hz": 45e6},
            "dc": {"supply_current_a": 85e-6, "node_voltages_v": {"vout": 0.5}}
        });
        assert_eq!(Shortfall::measure(&metrics, spec).unwrap().score(), 0.0);
        metrics["ac"]["unity_gain_hz"] = Value::Null;
        assert_eq!(
            Shortfall::measure(&metrics, spec).unwrap().violations(),
            ["ugf_below_minimum_or_crossing_missing"]
        );
    }

    #[test]
    fn proposes_unique_matched_moves_for_measured_shortfalls() {
        let baseline: Design = serde_json::from_str(DESIGN).unwrap();
        let initial = Dimensions::from_baseline(&baseline).unwrap();
        let mut visited = HashSet::from([initial]);
        let gain = Shortfall {
            gain: 0.5,
            ..Shortfall::default()
        };
        let (longer, _) = propose(initial, &gain, &visited).unwrap();
        assert!(longer.0[1] > initial.0[1] && longer.0[3] > initial.0[3]);
        assert!(visited.insert(longer));
        let (next, _) = propose(initial, &gain, &visited).unwrap();
        assert_ne!(next.0, longer.0);
        let candidate = longer.apply(&baseline);
        for pair in [["MN1", "MN2"], ["MP1", "MP2"]] {
            let [a, b] = pair.map(|name| {
                candidate
                    .instances
                    .iter()
                    .find(|mos| mos.name == name)
                    .unwrap()
            });
            assert_eq!((a.w_um, a.l_um), (b.w_um, b.l_um));
        }
        let current = Shortfall {
            current: 0.5,
            ..Shortfall::default()
        };
        let (less_current, _) = propose(longer, &current, &visited).unwrap();
        assert!(less_current.0[4] < longer.0[4]);
        assert_eq!(less_current.0[..4], longer.0[..4]);
        assert_eq!(
            serde_json::to_value(candidate.testbench).unwrap(),
            serde_json::to_value(baseline.testbench).unwrap()
        );
    }
}
