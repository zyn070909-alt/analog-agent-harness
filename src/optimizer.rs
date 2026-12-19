use crate::spectre_tools::{run_spectre_sim, valid_parameter_name, Mode, SimArgs};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

type Result<T> = std::result::Result<T, String>;
type Measurements = BTreeMap<String, f64>;
const DEFAULT_TRIALS: usize = 16;
const MAX_TRIALS: usize = 64;
const DEFAULT_TIMEOUT: u64 = 120;
const MAX_TIMEOUT: u64 = 600;
// Step sizes are fractions of the linear or logarithmic range.
const INITIAL_STEP: f64 = 0.25;
const MIN_STEP: f64 = 1.0 / 65_536.0;

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Scale {
    Linear,
    #[default]
    Log,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameter {
    name: String,
    min: f64,
    max: f64,
    initial: f64,
    #[serde(default)]
    scale: Scale,
    #[serde(default)]
    unit: String,
}

impl Parameter {
    fn narrow_log_span(&self) -> Option<f64> {
        let relative_span = (self.max - self.min) / self.min;
        (relative_span <= 1.0).then(|| relative_span.ln_1p())
    }

    fn axis(&self) -> (f64, f64, f64) {
        if matches!(self.scale, Scale::Log) {
            // ln_1p preserves the span of narrow intervals, even when ln(min) == ln(max).
            if let Some(span) = self.narrow_log_span() {
                return (0.0, span, 1.0);
            }
            return (self.min.ln(), self.max.ln(), 1.0);
        }
        let factor = if (self.max - self.min).is_finite() {
            1.0
        } else {
            0.5
        };
        (self.min * factor, self.max * factor, factor)
    }

    fn position_of(&self, value: f64) -> f64 {
        let (low, high, factor) = self.axis();
        let position = match self.scale {
            Scale::Linear => value * factor,
            Scale::Log if self.narrow_log_span().is_some() => {
                ((value - self.min) / self.min).ln_1p()
            }
            Scale::Log => value.ln(),
        };
        ((position - low) / (high - low)).clamp(0.0, 1.0)
    }

    fn value_at(&self, position: f64) -> f64 {
        if position == 0.0 {
            return self.min;
        }
        if position == 1.0 {
            return self.max;
        }
        let (low, high, factor) = self.axis();
        let value = match self.scale {
            Scale::Linear => (low * (1.0 - position) + high * position) / factor,
            Scale::Log if self.narrow_log_span().is_some() => {
                self.min + self.min * (high * position).exp_m1()
            }
            Scale::Log => (low + (high - low) * position).exp(),
        };
        value.clamp(self.min, self.max)
    }
}

#[derive(Deserialize)]
enum Operator {
    #[serde(rename = ">=")]
    AtLeast,
    #[serde(rename = "<=")]
    AtMost,
    #[serde(rename = "between")]
    Between,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Constraint {
    metric: String,
    op: Operator,
    target: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    weight: Option<f64>,
}

impl Constraint {
    fn bounds(&self) -> Result<(f64, f64)> {
        match (&self.op, self.target, self.min, self.max) {
            (Operator::AtLeast, Some(target), None, None) if target.is_finite() => {
                Ok((target, f64::INFINITY))
            }
            (Operator::AtMost, Some(target), None, None) if target.is_finite() => {
                Ok((f64::NEG_INFINITY, target))
            }
            (Operator::Between, None, Some(min), Some(max))
                if min.is_finite() && max.is_finite() && min <= max =>
            {
                Ok((min, max))
            }
            _ => Err(format!(
                "Constraint {:?} requires target for >= or <=, or ordered min and max for between.",
                self.metric
            )),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Maximize,
    Minimize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Objective {
    metric: String,
    direction: Direction,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Args {
    fixed_pex: Option<String>,
    device_bindings: Option<BTreeMap<String, String>>,
    netlist_path: String,
    parameters: Vec<Parameter>,
    constraints: Vec<Constraint>,
    objective: Option<Objective>,
    max_trials: Option<usize>,
    mode: Option<Mode>,
    timeout_secs: Option<u64>,
}

impl Args {
    fn validate(&self) -> Result<()> {
        let path = Path::new(&self.netlist_path);
        if path.is_absolute()
            || path
                .components()
                .any(|component| component == Component::ParentDir)
            || path.extension().and_then(|ext| ext.to_str()) != Some("scs")
        {
            return Err("netlist_path must be a relative .scs path within the project.".into());
        }
        if self.parameters.is_empty() || self.constraints.is_empty() {
            return Err("parameters and constraints must each contain at least one entry.".into());
        }
        if !(1..=MAX_TRIALS).contains(&self.max_trials.unwrap_or(DEFAULT_TRIALS)) {
            return Err(format!("max_trials must be between 1 and {MAX_TRIALS}."));
        }
        if !(1..=MAX_TIMEOUT).contains(&self.timeout_secs.unwrap_or(DEFAULT_TIMEOUT)) {
            return Err(format!("timeout_secs must be between 1 and {MAX_TIMEOUT}."));
        }
        let mut names = BTreeSet::new();
        for parameter in &self.parameters {
            if !valid_parameter_name(&parameter.name) || !names.insert(&parameter.name) {
                return Err(format!(
                    "Parameter name {:?} must be a unique Spectre identifier.",
                    parameter.name
                ));
            }
            if !parameter.min.is_finite()
                || !parameter.max.is_finite()
                || parameter.min >= parameter.max
                || !parameter.initial.is_finite()
                || !(parameter.min..=parameter.max).contains(&parameter.initial)
            {
                return Err(format!(
                    "Parameter {:?} requires finite min < max and initial within the bounds.",
                    parameter.name
                ));
            }
            if matches!(parameter.scale, Scale::Log) && parameter.min <= 0.0 {
                return Err(format!(
                    "Log-scale parameter {:?} requires positive bounds.",
                    parameter.name
                ));
            }
            if !parameter
                .unit
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic())
            {
                return Err(format!(
                    "Invalid unit suffix for parameter {:?}.",
                    parameter.name
                ));
            }
        }
        for constraint in &self.constraints {
            let weight = constraint.weight.unwrap_or(1.0);
            if constraint.metric.trim().is_empty() || !weight.is_finite() || weight <= 0.0 {
                return Err("Constraints require a metric and a positive finite weight.".into());
            }
        }
        if self
            .objective
            .as_ref()
            .is_some_and(|objective| objective.metric.trim().is_empty())
        {
            return Err("The objective requires a metric.".into());
        }
        Ok(())
    }
}

struct Limit<'a> {
    metric: &'a str,
    min: f64,
    max: f64,
    scale: f64,
    weight: f64,
}

impl Limit<'_> {
    fn violation(&self, value: Option<f64>) -> f64 {
        let Some(value) = value else { return 1.0 };
        let bound = if value < self.min {
            self.min
        } else if value > self.max {
            self.max
        } else {
            return 0.0;
        };
        let gap = (bound - value).abs();
        let scale_over_gap = if gap.is_infinite() {
            (self.scale * 0.5) / (bound * 0.5 - value * 0.5).abs()
        } else {
            self.scale / gap
        };
        // Compress relative distance to [0, 1], reserving 1 for missing measurements.
        (1.0 + scale_over_gap)
            .recip()
            .clamp(f64::MIN_POSITIVE, 1.0 - f64::EPSILON / 2.0)
    }
}

#[derive(Default)]
struct Evaluation {
    metrics: Measurements,
    run_dir: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct Trial {
    trial: usize,
    params: Measurements,
    metrics: Measurements,
    violation_score: f64,
    criteria_met: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    run_dir: Option<String>,
}

impl Trial {
    fn improves(&self, best: &Self, objective: Option<&Objective>) -> bool {
        if self.criteria_met != best.criteria_met {
            return self.criteria_met;
        }
        if self.violation_score != best.violation_score {
            return self.violation_score < best.violation_score;
        }
        let Some(objective) = objective else {
            return false;
        };
        match (
            self.metrics.get(&objective.metric),
            best.metrics.get(&objective.metric),
        ) {
            (Some(candidate), Some(incumbent)) => match objective.direction {
                Direction::Maximize => candidate > incumbent,
                Direction::Minimize => candidate < incumbent,
            },
            (Some(_), None) => true,
            _ => false,
        }
    }
}

struct Search<'a, E> {
    evaluate: E,
    limits: Vec<Limit<'a>>,
    history: Vec<Trial>,
    seen: BTreeSet<Vec<u64>>,
    has_measurement: bool,
    first_error: Option<String>,
}

impl<E> Search<'_, E>
where
    E: FnMut(&Measurements) -> Result<Evaluation>,
{
    fn measure(&mut self, params: Measurements) -> Result<Option<usize>> {
        // The serialized Spectre point is determined by the rounded f64 values and fixed units.
        let key = params
            .values()
            .map(|&value| if value == 0.0 { 0 } else { value.to_bits() })
            .collect();
        if !self.seen.insert(key) {
            return Ok(None);
        }
        let Evaluation {
            mut metrics,
            run_dir,
            error,
        } = (self.evaluate)(&params)?;
        if let Some(error) = error {
            self.first_error.get_or_insert(error);
            metrics.clear();
        }
        metrics.retain(|_, value| value.is_finite());

        let mut score = 0.0;
        let mut criteria_met = true;
        for limit in &self.limits {
            let value = metrics.get(limit.metric).copied();
            self.has_measurement |= value.is_some();
            let violation = limit.violation(value);
            criteria_met &= violation == 0.0;
            score += violation * limit.weight;
        }
        let index = self.history.len();
        self.history.push(Trial {
            trial: index + 1,
            params,
            metrics,
            violation_score: if criteria_met {
                0.0
            } else {
                score.max(f64::MIN_POSITIVE)
            },
            criteria_met,
            run_dir,
        });
        Ok(Some(index))
    }
}

fn optimize(
    args: &Args,
    evaluate: impl FnMut(&Measurements) -> Result<Evaluation>,
) -> Result<Value> {
    args.validate()?;
    let max_trials = args.max_trials.unwrap_or(DEFAULT_TRIALS);
    let objective = args.objective.as_ref();
    let largest_weight = args
        .constraints
        .iter()
        .map(|c| c.weight.unwrap_or(1.0))
        .fold(0.0, f64::max);
    let total_weight: f64 = args
        .constraints
        .iter()
        .map(|c| c.weight.unwrap_or(1.0) / largest_weight)
        .sum();
    let limits = args
        .constraints
        .iter()
        .map(|constraint| {
            let (min, max) = constraint.bounds()?;
            let scale = [min.abs(), max.abs()]
                .into_iter()
                .filter(|x| x.is_finite())
                .fold(0.0, f64::max);
            Ok(Limit {
                metric: &constraint.metric,
                min,
                max,
                scale: if scale == 0.0 { 1.0 } else { scale },
                weight: constraint.weight.unwrap_or(1.0) / largest_weight / total_weight,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut search = Search {
        evaluate,
        limits,
        history: Vec::new(),
        seen: BTreeSet::new(),
        has_measurement: false,
        first_error: None,
    };
    let mut position: Vec<_> = args
        .parameters
        .iter()
        .map(|p| p.position_of(p.initial))
        .collect();
    let initial = args
        .parameters
        .iter()
        .map(|p| (p.name.clone(), p.initial))
        .collect();
    search.measure(initial)?;

    let mut best = 0;
    let mut step = INITIAL_STEP;
    let termination = 'search: loop {
        if search.history[best].criteria_met && objective.is_none() {
            break "constraints_met";
        }
        if search.history.len() >= max_trials {
            break "budget_exhausted";
        }
        if step < MIN_STEP {
            break "search_space_exhausted";
        }

        // Poll both directions from the same incumbent before promoting the best neighbor.
        let anchor = best;
        let mut next_position = None;
        for (axis, parameter) in args.parameters.iter().enumerate() {
            for direction in [1.0, -1.0] {
                let mut moved = (position[axis] + direction * step).clamp(0.0, 1.0);
                let current = search.history[anchor].params[&parameter.name];
                let mut value = parameter.value_at(moved);
                if value == current && moved != position[axis] {
                    // A nonzero step can land on the incumbent when the bounds are
                    // only a few floats apart. Poll the nearest representable neighbor.
                    let adjacent = if direction > 0.0 {
                        current.next_up()
                    } else {
                        current.next_down()
                    };
                    value = adjacent.clamp(parameter.min, parameter.max);
                    moved = parameter.position_of(value);
                }
                let mut params = search.history[anchor].params.clone();
                params.insert(parameter.name.clone(), value);
                let Some(index) = search.measure(params)? else {
                    continue;
                };
                if search.history[index].improves(&search.history[best], objective) {
                    best = index;
                    next_position = Some((axis, moved));
                }
                if search.history[best].criteria_met && objective.is_none() {
                    break 'search "constraints_met";
                }
                if search.history.len() >= max_trials {
                    break 'search "budget_exhausted";
                }
            }
        }
        if let Some((axis, moved)) = next_position {
            position[axis] = moved;
        } else {
            step *= 0.5;
        }
    };

    if !search.has_measurement {
        let reason = search
            .first_error
            .as_deref()
            .unwrap_or("Check the analysis mode and metric names.");
        let run_dir = search.history[0]
            .run_dir
            .as_deref()
            .unwrap_or("unavailable");
        return Err(format!(
            "No trials returned a requested constraint metric. {reason} First run directory: {run_dir}."
        ));
    }
    let best = &search.history[best];
    Ok(json!({
        "ok": true,
        "criteria_met": best.criteria_met,
        "termination": termination,
        "trials_run": search.history.len(),
        "best_trial": best.trial,
        "best_params": best.params,
        "best_metrics": best.metrics,
        "best_run_dir": best.run_dir,
        "history": search.history,
    }))
}

pub(crate) fn optimize_circuit_params(
    ssh: Option<&str>,
    project: Option<&str>,
    args: Args,
) -> Result<Value> {
    match (args.fixed_pex.clone(), args.device_bindings.clone()) {
        (None, None) => optimize_with_spectre(args, |trial| run_spectre_sim(ssh, project, trial)),
        (Some(pex), Some(map)) => {
            if map.len() != args.parameters.len()
                || map.values().collect::<BTreeSet<_>>().len() != map.len()
                || args
                    .parameters
                    .iter()
                    .any(|p| !map.contains_key(&p.name) || p.min <= 0. || p.unit != "u")
            {
                return Err("Use unique instance.field bindings and positive sizes in u".into());
            }
            let mut result = optimize_with_spectre(args, |trial| {
                crate::spectre_tools::sensitivity(ssh, project, trial, &pex, &map)
            })?;
            result["screening_only"] = json!(true);
            result["requires_new_layout_and_extraction"] = json!(true);
            result["device_bindings"] = json!(map);
            result["fixed_pex"] = json!(pex);
            Ok(result)
        }
        _ => Err("Provide fixed_pex and device_bindings together".into()),
    }
}

fn optimize_with_spectre(
    args: Args,
    mut simulate: impl FnMut(SimArgs) -> Result<Value>,
) -> Result<Value> {
    let dc_signals = args
        .constraints
        .iter()
        .map(|c| c.metric.as_str())
        .chain(args.objective.iter().map(|o| o.metric.as_str()))
        .filter_map(|metric| metric.strip_prefix("dc.").map(str::to_owned))
        .collect::<BTreeSet<_>>();
    optimize(&args, |params| {
        let overrides = args
            .parameters
            .iter()
            .map(|p| (p.name.clone(), format!("{}{}", params[&p.name], p.unit)))
            .collect();
        let span = crate::tracing_store::start("spectre", "sizing trial");
        let result = simulate(SimArgs {
            pex_netlist_path: None,
            netlist_path: args.netlist_path.clone(),
            param_overrides: Some(overrides),
            mode: args.mode,
            timeout_secs: Some(args.timeout_secs.unwrap_or(DEFAULT_TIMEOUT)),
            dc_signals: dc_signals.clone(),
        });
        crate::tracing_store::finish(
            &span,
            if result.as_ref().is_ok_and(|v| v["ok"] == true) {
                "ok"
            } else {
                "error"
            },
        );
        let result = result?;
        let succeeded = result["ok"].as_bool() == Some(true);
        if succeeded
            && args.mode == Some(Mode::Raw)
            && result["metrics"]
                .as_object()
                .is_some_and(|metrics| metrics.is_empty())
        {
            let run_dir = result["run_dir"].as_str().unwrap_or("unavailable");
            return Err(format!("Spectre raw mode reports only run status. Select a mode that extracts metrics. Run directory: {run_dir}."));
        }
        Ok(Evaluation {
            metrics: result["metrics"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(name, value)| Some((name.clone(), value.as_f64()?)))
                .collect(),
            run_dir: result["run_dir"].as_str().map(str::to_owned),
            error: (!succeeded)
                .then(|| result["error"].as_str().unwrap_or("Spectre failed.").into()),
        })
    })
}

pub(crate) fn tool_schema() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": "optimize_circuit_params",
            "description": "Search parameters of a bound Spectre testbench in fresh simulation runs. Use metrics extracted by the selected mode, including dc.<signal> for saved scalar DC signals. Returns the best candidate and per-trial evidence.",
            "parameters": {
                "type": "object", "additionalProperties": false,
                "required": ["netlist_path", "parameters", "constraints"],
                "properties": {
                    "fixed_pex":{"type":"string","description":"Screening only. Extracted .pex.scs; use __IC_AGENT_PEX__ as first project include. Parasitics and diffusion remain fixed. Rebuild and extract before accepting."},
                    "device_bindings":{"type":"object","additionalProperties":{"type":"string"},"description":"Map each parameter to unique instance.field, e.g. MP3.w or XCC.lf. Positive dimensions in u only."},
                    "netlist_path": {"type": "string", "minLength": 1, "description": "Relative project path to a Spectre .scs testbench."},
                    "parameters": {"type": "array", "minItems": 1, "items": {
                        "type": "object", "additionalProperties": false, "required": ["name", "min", "max", "initial"],
                        "properties": {
                            "name": {"type": "string", "pattern": "^[A-Za-z_][A-Za-z0-9_]*$"},
                            "min": {"type": "number"}, "max": {"type": "number"}, "initial": {"type": "number"},
                            "scale": {"type": "string", "enum": ["linear", "log"], "default": "log"},
                            "unit": {"type": "string", "pattern": "^[A-Za-z]*$", "default": "", "description": "Spectre suffix appended to trial values. Bounds and results use this unit."}
                        }
                    }},
                    "constraints": {"type": "array", "minItems": 1, "items": {
                        "type": "object", "additionalProperties": false, "required": ["metric", "op"],
                        "properties": {
                            "metric": {"type": "string", "minLength": 1},
                            "op": {"type": "string", "enum": [">=", "<=", "between"]},
                            "target": {"type": "number"},
                            "min": {"type": "number"}, "max": {"type": "number"},
                            "weight": {"type": "number", "exclusiveMinimum": 0, "default": 1.0}
                        },
                        "oneOf": [
                            {"properties": {"op": {"enum": [">=", "<="]}}, "required": ["target"], "not": {"anyOf": [{"required": ["min"]}, {"required": ["max"]}]}},
                            {"properties": {"op": {"const": "between"}}, "required": ["min", "max"], "not": {"required": ["target"]}}
                        ]
                    }},
                    "objective": {
                        "type": "object", "additionalProperties": false, "required": ["metric", "direction"],
                        "properties": {
                            "metric": {"type": "string", "minLength": 1},
                            "direction": {"type": "string", "enum": ["maximize", "minimize"]}
                        }
                    },
                    "max_trials": {"type": "integer", "minimum": 1, "maximum": MAX_TRIALS, "default": DEFAULT_TRIALS},
                    "mode": {"type": "string", "enum": ["dc_ac_opamp", "dc_only", "raw"], "default": "dc_ac_opamp", "description": "DC modes extract saved scalars. Raw reports run status only."},
                    "timeout_secs": {"type": "integer", "minimum": 1, "maximum": MAX_TIMEOUT, "default": DEFAULT_TIMEOUT, "description": "Timeout for each trial."}
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basic_args() -> Value {
        json!({
            "netlist_path": "testbenches/example.scs",
            "parameters": [{"name": "r", "min": 1.0, "max": 5.0, "initial": 1.0, "scale": "linear", "unit": ""}],
            "constraints": [{"metric": "dc.sense", "op": ">=", "target": 3.0, "weight": 1.0}]
        })
    }

    #[test]
    fn isolated_sizing_budget_and_summary() {
        let mut input = basic_args();
        input["max_trials"] = json!(17);
        assert!(
            delegate_with(serde_json::from_value(input.clone()).unwrap(), |_| panic!()).is_err()
        );
        input["max_trials"] = json!(3);
        let mut n = 0;
        let data = delegate_with(serde_json::from_value(input).unwrap(), |_| {
            n += 1;
            Ok(json!({"ok":n>1,"metrics":{"dc.sense":n},"run_dir":"private"}))
        })
        .unwrap();
        assert_eq!(data.as_object().unwrap().len(), 5);
        assert_eq!(data["iterations"], 3);
        assert_eq!(data["spectre_errors"], 1);
        assert!(!data.to_string().contains("private"));
    }
    fn measure_resistance(params: &Measurements) -> Result<Evaluation> {
        Ok(Evaluation {
            metrics: BTreeMap::from([("dc.sense".into(), params["r"])]),
            ..Evaluation::default()
        })
    }

    #[test]
    fn rejects_invalid_args_before_evaluating() {
        for (path, value, message) in [
            ("/parameters", json!([]), "at least one"),
            ("/constraints", json!([]), "at least one"),
            ("/parameters/0/min", json!(5), "finite min < max"),
            ("/parameters/0/min", json!(6), "finite min < max"),
            ("/parameters/0/initial", json!(6), "initial within"),
            ("/parameters/0/initial", json!(0), "initial within"),
            ("/parameters/0/name", json!("r=0"), "unique Spectre"),
            (
                "/parameters/0/unit",
                json!("u\ninclude"),
                "Invalid unit suffix",
            ),
            ("/constraints/0/op", json!("between"), "ordered min and max"),
            ("/constraints/0/metric", json!("  "), "require a metric"),
            ("/constraints/0/weight", json!(-1), "positive finite weight"),
            ("/netlist_path", json!("../example.scs"), "relative .scs"),
            ("/netlist_path", json!("/example.scs"), "relative .scs"),
            ("/netlist_path", json!("example.sp"), "relative .scs"),
        ] {
            let mut input = basic_args();
            *input.pointer_mut(path).unwrap() = value;
            let args = serde_json::from_value(input).unwrap();
            let error = optimize(&args, |_| panic!("invalid args reached evaluator")).unwrap_err();
            assert!(error.contains(message), "{path}: {error}");
        }
        for (key, value) in [
            ("max_trials", json!(0)),
            ("max_trials", json!(65)),
            ("timeout_secs", json!(0)),
            ("timeout_secs", json!(601)),
        ] {
            let mut input = basic_args();
            input[key] = value;
            let args = serde_json::from_value(input).unwrap();
            let error =
                optimize(&args, |_| panic!("invalid bounds reached evaluator")).unwrap_err();
            assert!(error.contains(key), "{error}");
        }

        let mut input = basic_args();
        input["parameters"][0]["min"] = json!(0);
        input["parameters"][0]["initial"] = json!(0);
        input["parameters"][0]
            .as_object_mut()
            .unwrap()
            .remove("scale");
        let args = serde_json::from_value(input).unwrap();
        assert!(optimize(&args, |_| panic!(
            "log scale must default to positive bounds"
        ))
        .unwrap_err()
        .contains("positive bounds"));
    }

    #[test]
    fn rejects_unknown_fields_and_invalid_enum_values() {
        for (object, field, value) in [
            ("", "project", json!("/other")),
            ("", "mode", json!("transient")),
            ("/parameters/0", "max_step", json!(2)),
            ("/parameters/0", "scale", json!("exponential")),
            ("/constraints/0", "op", json!(">")),
            ("/constraints/0", "other", json!(2)),
            ("/objective", "direction", json!("median")),
            ("/objective", "unit", json!("u")),
        ] {
            let mut input = basic_args();
            input["objective"] = json!({"metric": "dc.sense", "direction": "minimize"});
            input.pointer_mut(object).unwrap()[field] = value;
            assert!(
                serde_json::from_value::<Args>(input).is_err(),
                "{object}/{field}"
            );
        }
    }

    // Fixed-overdrive second stage and square-law input pair, with two poles and a
    // Miller RHP zero. Widths are in um and Cc is in pF.
    fn miller_ota(params: &Measurements) -> Result<Evaluation> {
        let (w_in, w_load, w_mp3, cc) = (
            params["w_in"],
            params["w_load"],
            params["w_mp3"],
            params["cc"] * 1e-12,
        );
        let gm_in = 155e-6 * (w_in / 4.0).sqrt();
        let gm_second = 800e-6 * (w_mp3 / 12.0).sqrt();
        let r_first = (1.0 / 220e3 + (w_load / 4.0) / 600e3).recip();
        let r_second = (1.0 / 85e3 + (w_mp3 / 12.0) / 400e3).recip();
        let gain = gm_in * r_first * gm_second * r_second;
        let unity_omega = gm_in / cc;
        let second_pole = gm_second / (2.2e-12 + 20e-15 * w_mp3);
        let rhp_zero = gm_second / cc;
        let phase_margin = 90.0
            - (unity_omega / second_pole).atan().to_degrees()
            - (unity_omega / rhp_zero).atan().to_degrees();
        let idd = 42e-6 + 0.5 * gm_second * 0.12 + w_load * 0.9e-6;
        let vout = 0.6 + 0.15 * (w_mp3 / (3.0 * w_load)).ln();
        Ok(Evaluation {
            metrics: BTreeMap::from([
                ("low_freq_gain_db".into(), 20.0 * gain.log10()),
                ("ugf_hz".into(), unity_omega / std::f64::consts::TAU),
                ("phase_margin_deg".into(), phase_margin),
                ("idd_a".into(), idd),
                ("vout_v".into(), vout),
            ]),
            run_dir: Some(format!("evidence/{w_in}-{w_load}-{w_mp3}-{cc}")),
            error: None,
        })
    }

    #[test]
    fn optimizes_mixed_scale_miller_ota_and_improves_feasible_objective() {
        let mut input = json!({
            "netlist_path": "ota.scs",
            "parameters": [
                {"name": "w_in", "min": 2.0, "max": 12.0, "initial": 3.0, "unit": "u"},
                {"name": "w_load", "min": 1.0, "max": 10.0, "initial": 2.0, "scale": "log", "unit": "u"},
                {"name": "w_mp3", "min": 4.0, "max": 30.0, "initial": 5.0, "scale": "log", "unit": "u"},
                {"name": "cc", "min": 0.3, "max": 3.0, "initial": 0.45, "scale": "linear", "unit": "p"}
            ],
            "constraints": [
                {"metric": "low_freq_gain_db", "op": ">=", "target": 64.0},
                {"metric": "ugf_hz", "op": ">=", "target": 12e6},
                {"metric": "phase_margin_deg", "op": ">=", "target": 52.0},
                {"metric": "idd_a", "op": "<=", "target": 108e-6},
                {"metric": "vout_v", "op": "between", "min": 0.49, "max": 0.71}
            ],
            "max_trials": 64
        });
        let feasible =
            optimize(&serde_json::from_value(input.clone()).unwrap(), miller_ota).unwrap();
        assert_eq!(feasible["history"][0]["criteria_met"], false);
        assert_eq!(
            feasible["criteria_met"], true,
            "{}",
            feasible["best_metrics"]
        );
        assert_eq!(feasible["termination"], "constraints_met");
        assert_eq!(feasible["trials_run"], feasible["best_trial"]);

        input["objective"] = json!({"metric": "ugf_hz", "direction": "maximize"});
        let args = serde_json::from_value(input).unwrap();
        let optimized = optimize(&args, miller_ota).unwrap();
        let history = optimized["history"].as_array().unwrap();
        let best = &history[optimized["best_trial"].as_u64().unwrap() as usize - 1];
        assert_eq!(optimized["termination"], "budget_exhausted");
        assert_eq!(optimized["trials_run"], 64);
        assert_eq!(
            optimized["criteria_met"], true,
            "{}",
            optimized["best_metrics"]
        );
        assert_eq!(best["violation_score"], 0.0);
        assert_eq!(best["params"], optimized["best_params"]);
        assert_eq!(best["metrics"], optimized["best_metrics"]);
        assert_eq!(best["run_dir"], optimized["best_run_dir"]);
        let metrics = &optimized["best_metrics"];
        assert!(
            metrics["ugf_hz"].as_f64().unwrap()
                > feasible["best_metrics"]["ugf_hz"].as_f64().unwrap()
        );
        assert!(metrics["low_freq_gain_db"].as_f64().unwrap() >= 64.0);
        assert!(metrics["phase_margin_deg"].as_f64().unwrap() >= 52.0);
        assert!(metrics["idd_a"].as_f64().unwrap() <= 108e-6);
        assert!((0.49..=0.71).contains(&metrics["vout_v"].as_f64().unwrap()));
        assert_ne!(best["params"]["cc"], history[0]["params"]["cc"]);
        assert_ne!(best["params"]["w_mp3"], history[0]["params"]["w_mp3"]);
        assert_eq!(optimized, optimize(&args, miller_ota).unwrap());
    }

    #[test]
    fn between_uses_both_bounds_and_accepts_endpoints() {
        for initial in [1.0, 5.0] {
            let mut input = basic_args();
            input["parameters"][0]["initial"] = json!(initial);
            input["constraints"] =
                json!([{"metric": "dc.sense", "op": "between", "min": 2.0, "max": 4.0}]);
            let result =
                optimize(&serde_json::from_value(input).unwrap(), measure_resistance).unwrap();
            assert_eq!(result["history"][0]["criteria_met"], false);
            assert_eq!(result["termination"], "constraints_met");
            assert_eq!(result["trials_run"], 2);
            assert_eq!(
                result["best_metrics"]["dc.sense"],
                if initial == 1.0 { 2.0 } else { 4.0 }
            );
        }
    }

    #[test]
    fn returns_closest_candidate_when_budget_is_infeasible() {
        let mut input = basic_args();
        input["constraints"][0]["target"] = json!(6.0);
        input["objective"] = json!({"metric": "dc.sense", "direction": "minimize"});
        input["max_trials"] = json!(3);
        let result = optimize(&serde_json::from_value(input).unwrap(), measure_resistance).unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["criteria_met"], false);
        assert_eq!(result["termination"], "budget_exhausted");
        assert_eq!(result["trials_run"], 3);
        assert_eq!(result["best_trial"], 3);
        assert_eq!(result["best_params"]["r"], 3.0);
        let scores: Vec<_> = result["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["violation_score"].as_f64().unwrap())
            .collect();
        assert!(scores.windows(2).all(|pair| pair[0] > pair[1]));
    }

    #[test]
    fn shrinks_step_without_repeating_rounded_spectre_points() {
        let bound = 1e20_f64;
        let next = f64::from_bits(bound.to_bits() + 1);
        let mut args: Args = serde_json::from_value(basic_args()).unwrap();
        args.parameters[0].min = bound;
        args.parameters[0].initial = bound;
        args.parameters[0].max = next;
        args.parameters[0].scale = Scale::Log;
        args.constraints[0].target = Some(1e21);
        args.max_trials = Some(64);
        let mut evaluated = BTreeSet::new();
        let result = optimize(&args, |params| {
            assert!(evaluated.insert(params["r"].to_bits()));
            measure_resistance(params)
        })
        .unwrap();
        assert_eq!(result["termination"], "search_space_exhausted");
        assert_eq!(result["trials_run"], 2);
        assert_eq!(evaluated, BTreeSet::from([bound.to_bits(), next.to_bits()]));
    }

    #[test]
    fn recovers_from_failed_and_incomplete_trials_without_marking_them_feasible() {
        let mut input = basic_args();
        input["parameters"][0]["initial"] = json!(2.0);
        input["constraints"][0]["op"] = json!("<=");
        input["constraints"][0]["target"] = json!(1.0);
        let args = serde_json::from_value(input).unwrap();
        let result = optimize(&args, |params| match params["r"] {
            2.0 => Ok(Evaluation {
                error: Some("Spectre failed".into()),
                run_dir: Some("failed".into()),
                ..Evaluation::default()
            }),
            3.0 => Ok(Evaluation::default()),
            _ => measure_resistance(params),
        })
        .unwrap();
        assert_eq!(result["criteria_met"], true);
        assert_eq!(result["history"][0]["run_dir"], "failed");
        assert_eq!(result["history"][0]["criteria_met"], false);
        assert_eq!(result["history"][1]["violation_score"], 1.0);
        assert_eq!(result["history"][1]["criteria_met"], false);
    }

    #[test]
    fn forwards_trial_overrides_and_can_minimize_a_saved_dc_metric() {
        let args = serde_json::from_value(json!({
            "netlist_path": "divider.scs",
            "parameters": [{"name": "r", "min": 1.0, "max": 5.0, "initial": 4.0, "scale": "linear", "unit": "k"}],
            "constraints": [{"metric": "dc.tap", "op": ">=", "target": 1.0}],
            "objective": {"metric": "dc.source:p", "direction": "minimize"},
            "mode": "dc_only",
            "timeout_secs": 4,
            "max_trials": 6
        })).unwrap();

        let mut overrides = Vec::new();
        let result = optimize_with_spectre(args, |trial| {
            assert_eq!(trial.netlist_path, "divider.scs");
            assert!(trial.mode == Some(Mode::DcOnly));
            assert_eq!(trial.timeout_secs, Some(4));
            assert_eq!(
                trial.dc_signals,
                BTreeSet::from(["tap".into(), "source:p".into()])
            );
            let expression = &trial.param_overrides.unwrap()["r"];
            let value: f64 = expression.strip_suffix('k').unwrap().parse().unwrap();
            overrides.push(expression.clone());
            Ok(json!({
                "ok": true, "metrics": {"dc.tap": value, "dc.source:p": value},
                "run_dir": format!("runs/{expression}")
            }))
        })
        .unwrap();
        assert_eq!(overrides[0], "4k");
        assert_eq!(result["criteria_met"], true);
        assert_eq!(result["best_params"]["r"], 1.0);
        assert_eq!(result["best_run_dir"], "runs/1k");
    }
}

pub(crate) fn delegate_schema() -> Value {
    let mut s = tool_schema();
    let f = &mut s["function"];
    f["name"] = json!("delegate_schematic_optimization");
    f["description"]=json!("Run isolated schematic Spectre sizing. Returns only best parameters, metrics, iteration and error counts and trace span ID.");
    let props = f["parameters"]["properties"].as_object_mut().unwrap();
    props.remove("fixed_pex");
    props.remove("device_bindings");
    props.get_mut("max_trials").unwrap()["maximum"] = json!(16);
    props.get_mut("timeout_secs").unwrap()["maximum"] = json!(120);
    s
}
pub(crate) fn delegate(ssh: Option<&str>, project: Option<&str>, args: Args) -> Result<Value> {
    delegate_with(args, |trial| run_spectre_sim(ssh, project, trial))
}
fn delegate_with(args: Args, mut simulate: impl FnMut(SimArgs) -> Result<Value>) -> Result<Value> {
    if args.fixed_pex.is_some()
        || args.device_bindings.is_some()
        || args.max_trials.unwrap_or(16) > 16
        || args.timeout_secs.unwrap_or(120) > 120
    {
        return Err("Schematic only, maximum 16 trials of 120 seconds each".into());
    }
    let id = crate::tracing_store::current();
    let mut errors = 0;
    let r = optimize_with_spectre(args, |trial| {
        let result = simulate(trial)?;
        if result["ok"] != true {
            errors += 1
        }
        Ok(result)
    })?;
    Ok(
        json!({"best_params":r["best_params"],"metrics":r["best_metrics"],"iterations":r["trials_run"],"spectre_errors":errors,"trace_span_id":id}),
    )
}
