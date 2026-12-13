use crate::bridge::skill_string;
use crate::gnn_constraints::{self, Device, Graph, Polarity};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const DEFAULT_CLEARANCE_UM: f64 = 2.0;
const DEFAULT_PAIR_OFFSET_UM: f64 = 2.0;
const DEFAULT_VIEW: &str = "layout";
const MOS_MARGIN_UM: f64 = 1.0;
const PASSIVE_MARGIN_UM: f64 = 0.005;
const GAP_MARGIN_UM: f64 = 0.002;
const MAX_PASSIVES: usize = 512;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlaceArgs {
    netlist_path: Option<String>,
    netlist_text: Option<String>,
    subckt: Option<String>,
    pdk_library: String,
    target_library: Option<String>,
    target_cell: Option<String>,
    target_view: Option<String>,
    symmetry_pairs: Option<Vec<[String; 2]>>,
    min_clearance_um: Option<f64>,
    pair_x_offset_um: Option<f64>,
    #[serde(default)]
    on_chip_passives: Vec<Passive>,
    emit_skill: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Passive {
    name: String,
    cell: String,
    width_um: Option<f64>,
    height_um: Option<f64>,
    finger_array: Option<FingerArray>,
    #[serde(default)]
    params: BTreeMap<String, f64>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct FingerArray {
    pitch_um: f64,
    length_overhead_um: f64,
    array_overhead_um: f64,
}

impl Passive {
    // Fresh R0 SMIC55 MOM submasters have a total length enclosure of
    // 1.70 µm and 2.90 µm beyond the (nf - 1) finger intervals.
    const SMIC55_MOM: FingerArray = FingerArray {
        pitch_um: 0.20,
        length_overhead_um: 1.70,
        array_overhead_um: 2.90,
    };

    fn is_smic55_mom(&self, pdk: &str) -> bool {
        pdk == "smic55llrf_121825" && self.cell == "mom_2t_ckt"
    }

    fn dimensions_um(&self, pdk: &str) -> Result<[f64; 2], String> {
        let length = self.params.get("lr").or_else(|| self.params.get("lf"));
        let fingers = self.params.get("nf");
        let calibrated = self.is_smic55_mom(pdk) && length.is_some() && fingers.is_some();
        let array = calibrated.then_some(Self::SMIC55_MOM).or(self.finger_array);
        let estimated = if let Some(array) = array {
            let length = length
                .or_else(|| self.params.get("l"))
                .ok_or("Finger-array passive requires lr, lf or l.")?;
            let span = match fingers {
                Some(&nf) if nf.is_finite() && nf >= 1.0 && nf.fract() == 0.0 => nf - 1.0,
                _ => return Err("Finger-array passive requires a positive integer nf.".into()),
            };
            let pitch = positive(array.pitch_um, "Passive finger pitch")?;
            if [array.length_overhead_um, array.array_overhead_um]
                .into_iter()
                .any(|value| !value.is_finite() || value < 0.0)
            {
                return Err(
                    "Passive finger-array overheads must be finite and nonnegative.".into(),
                );
            }
            [
                positive(*length, "Passive finger length")? * 1e6 + array.length_overhead_um,
                span * pitch + array.array_overhead_um,
            ]
        } else {
            [
                self.params.get("w").copied().unwrap_or_default() * 1e6,
                self.params.get("l").copied().unwrap_or_default() * 1e6,
            ]
        };

        let extent = |hint: Option<f64>, estimate: f64, field: &str| {
            let minimum = hint
                .map(|size| positive(size, field))
                .transpose()?
                .unwrap_or_default();
            if !estimate.is_finite() {
                return Err(format!("{field} estimate must be finite."));
            }
            positive(minimum.max(estimate), field)
        };
        Ok([
            extent(self.width_um, estimated[0], "Passive width_um")?,
            extent(self.height_um, estimated[1], "Passive height_um")?,
        ])
    }
}

pub(crate) fn tool_schema() -> Value {
    let finger_array = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["pitch_um", "length_overhead_um", "array_overhead_um"],
        "description": "R0 geometry for an uncalibrated fingered passive. Width is finger length plus length overhead. Height is (nf - 1) times pitch plus array overhead. The built-in SMIC55 mom_2t_ckt profile takes precedence when lr or lf and nf are supplied.",
        "properties": {
            "pitch_um": {"type": "number", "exclusiveMinimum": 0},
            "length_overhead_um": {"type": "number", "minimum": 0},
            "array_overhead_um": {"type": "number", "minimum": 0}
        }
    });
    json!({
        "type": "function",
        "function": {
            "name": "analog_place_layout",
            "description": "Plan mirrored MOS placement from a flat CDL, SPICE, or Spectre scope and estimate instance clearance. MOS model names must identify layout masters. Supply numeric L and FW or total W; NF defaults to one. Optionally emit SKILL for a fresh Virtuoso layout. The script checks generated PCell bounds before saving. This tool does not write OA.",
            "parameters": {
                "type": "object",
                "additionalProperties": false,
                "required": ["pdk_library"],
                "oneOf": [{"required": ["netlist_path"]}, {"required": ["netlist_text"]}],
                "if": {"properties": {"emit_skill": {"const": false}}, "required": ["emit_skill"]},
                "else": {"required": ["target_library", "target_cell"]},
                "properties": {
                    "netlist_path": {"type": "string", "minLength": 1, "description": "Path relative to the bound local project."},
                    "netlist_text": {"type": "string", "minLength": 1},
                    "subckt": {"type": "string", "minLength": 1},
                    "pdk_library": {"type": "string", "minLength": 1},
                    "target_library": {"type": "string", "minLength": 1},
                    "target_cell": {"type": "string", "minLength": 1},
                    "target_view": {"type": "string", "minLength": 1, "default": DEFAULT_VIEW},
                    "symmetry_pairs": {
                        "type": "array",
                        "description": "Device names in left/right order. Explicit pairs take precedence over overlapping GNN matches. An empty list disables pairing.",
                        "items": {"type": "array", "minItems": 2, "maxItems": 2, "items": {"type": "string", "minLength": 1}}
                    },
                    "min_clearance_um": {"type": "number", "exclusiveMinimum": 0, "default": DEFAULT_CLEARANCE_UM},
                    "pair_x_offset_um": {"type": "number", "exclusiveMinimum": 0, "default": DEFAULT_PAIR_OFFSET_UM, "description": "Minimum origin distance from the symmetry axis for a paired MOS."},
                    "on_chip_passives": {"type": "array", "maxItems": MAX_PASSIVES, "items": {
                        "type": "object", "additionalProperties": false,
                        "required": ["name", "cell"],
                        "properties": {
                            "name": {"type": "string", "minLength": 1},
                            "cell": {"type": "string", "minLength": 1},
                            "width_um": {"type": "number", "exclusiveMinimum": 0, "description": "Minimum R0 footprint width. Supply when the PCell parameters do not determine it."},
                            "height_um": {"type": "number", "exclusiveMinimum": 0, "description": "Minimum R0 footprint height. Supply when the PCell parameters do not determine it."},
                            "finger_array": finger_array,
                            "params": {"type": "object", "additionalProperties": {"type": "number"}, "description": "Numeric PCell parameters. Footprint lengths w/l and lr/lf are in meters, with lr/lf/l supplying finger length and nf supplying the finger count. SMIC55 mom_2t_ckt accepts lf as an alias for the OA parameter lr."}
                        }
                    }},
                    "emit_skill": {"type": "boolean", "default": true}
                }
            }
        }
    })
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Row {
    NmosBias,
    NmosSignal,
    Pmos,
    Passive,
}

impl Row {
    const ACTIVE: [Self; 3] = [Self::NmosBias, Self::NmosSignal, Self::Pmos];

    fn for_mos(graph: &Graph, device: &Device) -> Self {
        if device.polarity == Polarity::P {
            Self::Pmos
        } else if graph.is_nmos_bias(device) {
            Self::NmosBias
        } else {
            Self::NmosSignal
        }
    }
}

#[derive(Clone, Copy, Serialize, PartialEq)]
enum Orientation {
    R0,
    MY,
}

impl Orientation {
    fn skill(self) -> &'static str {
        match self {
            Self::R0 => "R0",
            Self::MY => "MY",
        }
    }
}

#[derive(Clone, Copy)]
struct MosSize {
    fw: f64,
    l: f64,
    fingers: f64,
}

impl MosSize {
    fn from_device(device: &Device) -> Result<Self, String> {
        let name = &device.name;
        if device.invalid_dimensions {
            return Err(format!(
                "{name} has a nonnumeric or nonpositive MOS dimension."
            ));
        }
        let fingers = device.fingers.unwrap_or(1.0);
        if fingers.fract() != 0.0 {
            return Err(format!("{name} must have a positive integer finger count."));
        }
        if device.multiplicity.is_some_and(|m| m != 1.0) {
            return Err(format!("{name} uses multiplicity m != 1. Expand parallel MOS instances in the input netlist."));
        }
        let fw = device
            .finger_width
            .or_else(|| device.width.map(|w| w / fingers))
            .ok_or_else(|| format!("{name} requires a numeric W or FW."))?;
        let l = device
            .length
            .ok_or_else(|| format!("{name} requires a numeric L."))?;
        positive(fw, "Per-finger width")?;
        Ok(Self { fw, l, fingers })
    }

    fn half_width_um(self) -> f64 {
        // Allow one contact pitch per finger plus end enclosure on either side
        // of the origin. The PCell's exact envelope is checked when applying SKILL.
        (self.l * 1e6 + MOS_MARGIN_UM) * self.fingers + MOS_MARGIN_UM
    }

    fn above_origin_um(self) -> f64 {
        self.fw * 1e6 + MOS_MARGIN_UM
    }

    fn params(self) -> BTreeMap<&'static str, f64> {
        BTreeMap::from([("fw", self.fw), ("l", self.l), ("fingers", self.fingers)])
    }
}

// Bounding boxes use [left, bottom, right, top] in layout micrometers.
type Bounds = [f64; 4];

#[derive(Serialize)]
struct Placement<'a> {
    name: &'a str,
    cell: &'a str,
    row: Row,
    orientation: Orientation,
    x_um: f64,
    y_um: f64,
    bbox_um: Bounds,
    params: BTreeMap<&'a str, f64>,
}

fn positive(value: f64, field: &str) -> Result<f64, String> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(format!("{field} must be finite and positive."))
    }
}

fn validate_name(value: &str, field: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        Err(format!(
            "{field} must be nonblank and contain no control characters."
        ))
    } else {
        Ok(())
    }
}

fn resolve_pairs(
    graph: &Graph,
    explicit: &[[String; 2]],
    inferred: &[[String; 2]],
) -> Result<Vec<[usize; 2]>, String> {
    let indices: BTreeMap<_, _> = graph
        .devices
        .iter()
        .enumerate()
        .map(|(id, device)| (device.name.to_ascii_lowercase(), id))
        .collect();
    let mut claimed = BTreeSet::new();
    let mut pairs = Vec::new();
    for (manual, matches) in [(true, explicit), (false, inferred)] {
        for [a, b] in matches {
            let lookup = |name: &str| {
                indices
                    .get(&name.to_ascii_lowercase())
                    .copied()
                    .ok_or_else(|| format!("Unknown MOSFET in symmetry_pairs: {name}."))
            };
            let [a_id, b_id] = [lookup(a)?, lookup(b)?];
            if a_id == b_id || claimed.contains(&a_id) || claimed.contains(&b_id) {
                if manual {
                    return Err(format!("Symmetry pair {a}/{b} reuses a MOSFET."));
                }
                continue;
            }
            if graph.devices[a_id].polarity != graph.devices[b_id].polarity {
                return Err(format!(
                    "Symmetry pair {a}/{b} must have the same MOS polarity."
                ));
            }
            claimed.extend([a_id, b_id]);
            pairs.push([a_id, b_id]);
        }
    }
    Ok(pairs)
}

fn place_active<'a>(
    graph: &'a Graph,
    sizes: &[MosSize],
    pairs: &[[usize; 2]],
    gap: f64,
    pair_offset: f64,
) -> Vec<Placement<'a>> {
    let mut rows: [Vec<(usize, Option<usize>)>; 3] = std::array::from_fn(|_| Vec::new());
    let mut paired = BTreeSet::new();
    for &[a, b] in pairs {
        let row_a = Row::for_mos(graph, &graph.devices[a]) as usize;
        let row_b = Row::for_mos(graph, &graph.devices[b]) as usize;
        rows[row_a.min(row_b)].push((a, Some(b)));
        paired.extend([a, b]);
    }
    for (id, device) in graph.devices.iter().enumerate() {
        if !paired.contains(&id) {
            rows[Row::for_mos(graph, device) as usize].push((id, None));
        }
    }

    let mut placements = Vec::new();
    let mut y = MOS_MARGIN_UM;
    for (row, groups) in Row::ACTIVE
        .into_iter()
        .zip(rows)
        .filter(|(_, groups)| !groups.is_empty())
    {
        let mut left: f64 = 0.0;
        let mut right: f64 = 0.0;
        let mut top = y;
        for (group_index, (first, second)) in groups.into_iter().enumerate() {
            // A pair reserves identical slots even if a manual override matches unequal devices.
            let size = sizes[first];
            let mut half_width = size.half_width_um();
            let mut above = size.above_origin_um();
            if let Some(id) = second {
                half_width = half_width.max(sizes[id].half_width_um());
                above = above.max(sizes[id].above_origin_um());
            }
            let mut add = |id: usize, x: f64, orientation| {
                let device = &graph.devices[id];
                placements.push(Placement {
                    name: &device.name,
                    cell: &device.model,
                    row,
                    orientation,
                    x_um: x,
                    y_um: y,
                    bbox_um: [x - half_width, y - MOS_MARGIN_UM, x + half_width, y + above],
                    params: sizes[id].params(),
                });
            };
            match second {
                Some(other) => {
                    let x = (right + half_width + if group_index == 0 { gap / 2.0 } else { gap })
                        .max(pair_offset);
                    add(first, -x, Orientation::R0);
                    add(other, x, Orientation::MY);
                    left = x + half_width;
                    right = left;
                }
                None if group_index == 0 => {
                    add(first, 0.0, Orientation::R0);
                    left = half_width;
                    right = half_width;
                }
                None if right <= left => {
                    let x = right + gap + half_width;
                    add(first, x, Orientation::R0);
                    right = x + half_width;
                }
                None => {
                    let x = left + gap + half_width;
                    add(first, -x, Orientation::R0);
                    left = x + half_width;
                }
            }
            top = top.max(y + above);
        }
        y = top + gap + MOS_MARGIN_UM;
    }
    placements
}

fn place_passives<'a>(
    placements: &mut Vec<Placement<'a>>,
    passives: &'a [Passive],
    pdk: &str,
    gap: f64,
) -> Result<(), String> {
    let left = placements.iter().map(|p| p.bbox_um[2]).fold(0.0, f64::max) + gap;
    let mut bottom = 0.0;
    for passive in passives {
        let [width, height] = passive
            .dimensions_um(pdk)
            .map_err(|error| format!("{}: {error}", passive.name))?;
        let right = left + width + 2.0 * PASSIVE_MARGIN_UM;
        let top = bottom + height + 2.0 * PASSIVE_MARGIN_UM;
        placements.push(Placement {
            name: &passive.name,
            cell: &passive.cell,
            row: Row::Passive,
            orientation: Orientation::R0,
            x_um: f64::midpoint(left, right),
            y_um: f64::midpoint(bottom, top),
            bbox_um: [left, bottom, right, top],
            params: passive
                .params
                .iter()
                .map(|(k, &v)| (k.as_str(), v))
                .collect(),
        });
        bottom = top + gap;
    }
    Ok(())
}

fn verify_placement(
    placements: &[Placement<'_>],
    clearance: f64,
) -> Result<(Bounds, usize, Option<f64>), String> {
    let mut total = placements[0].bbox_um;
    let mut overlap_count = 0;
    let mut min_clearance = None::<f64>;
    for (index, p) in placements.iter().enumerate() {
        let [l, b, r, t] = p.bbox_um;
        if !p.bbox_um.into_iter().all(f64::is_finite) || l >= r || b >= t {
            return Err(format!("Invalid placement bounds for {}.", p.name));
        }
        total = [
            total[0].min(l),
            total[1].min(b),
            total[2].max(r),
            total[3].max(t),
        ];
        for other in &placements[..index] {
            let [ol, ob, or, ot] = other.bbox_um;
            let dx = (ol - r).max(l - or);
            let dy = (ob - t).max(b - ot);
            if dx < 0.0 && dy < 0.0 {
                overlap_count += 1;
            }
            let distance = dx.max(0.0).hypot(dy.max(0.0));
            min_clearance = Some(min_clearance.map_or(distance, |min| min.min(distance)));
        }
    }
    if overlap_count != 0 || min_clearance.is_some_and(|actual| actual < clearance) {
        return Err("Placement failed the pairwise overlap or clearance check.".into());
    }
    Ok((total, overlap_count, min_clearance))
}

fn symmetry_error(placements: &[Placement<'_>], pairs: &[[String; 2]]) -> f64 {
    let by_name: BTreeMap<_, _> = placements.iter().map(|p| (p.name, p)).collect();
    pairs
        .iter()
        .map(|[a, b]| {
            let [left, right] = [by_name[a.as_str()], by_name[b.as_str()]];
            (left.x_um + right.x_um).hypot(left.y_um - right.y_um)
        })
        .fold(0.0, f64::max)
}

pub(crate) fn run(
    ssh: Option<&str>,
    project: Option<&str>,
    mut args: PlaceArgs,
) -> Result<Value, String> {
    let path = args.netlist_path.as_deref();
    let view = args.target_view.as_deref().unwrap_or(DEFAULT_VIEW);
    validate_name(&args.pdk_library, "pdk_library")?;
    validate_name(view, "target_view")?;
    let target = if args.emit_skill.unwrap_or(true) {
        let lib = args
            .target_library
            .as_deref()
            .ok_or("target_library is required when emitting SKILL.")?;
        let cell = args
            .target_cell
            .as_deref()
            .ok_or("target_cell is required when emitting SKILL.")?;
        validate_name(lib, "target_library")?;
        validate_name(cell, "target_cell")?;
        Some((lib, cell))
    } else {
        None
    };
    let clearance = positive(
        args.min_clearance_um.unwrap_or(DEFAULT_CLEARANCE_UM),
        "min_clearance_um",
    )?;
    let pair_offset = positive(
        args.pair_x_offset_um.unwrap_or(DEFAULT_PAIR_OFFSET_UM),
        "pair_x_offset_um",
    )?;
    if args.on_chip_passives.len() > MAX_PASSIVES {
        return Err(format!("Provide at most {MAX_PASSIVES} on-chip passives."));
    }
    let text = gnn_constraints::read_input(ssh, project, path, args.netlist_text)?;
    let detect_pairs = args
        .symmetry_pairs
        .as_ref()
        .is_none_or(|pairs| !pairs.is_empty());
    let (graph, inferred) =
        gnn_constraints::placement_input(&text, args.subckt.as_deref(), path, detect_pairs)?;
    let mut sizes = Vec::new();
    let mut names = BTreeSet::new();
    for device in &graph.devices {
        validate_name(&device.name, "MOS instance name")?;
        validate_name(&device.model, "MOS model")?;
        if device.polarity == Polarity::Unknown {
            return Err(format!(
                "Unknown MOS polarity for {} ({}).",
                device.name, device.model
            ));
        }
        names.insert(device.name.to_ascii_lowercase());
        sizes.push(MosSize::from_device(device)?);
    }
    for passive in &mut args.on_chip_passives {
        validate_name(&passive.name, "Passive name")?;
        validate_name(&passive.cell, "Passive cell")?;
        if !names.insert(passive.name.to_ascii_lowercase()) {
            return Err(format!("Duplicate placement instance: {}.", passive.name));
        }
        for (name, value) in &passive.params {
            validate_name(name, "Passive parameter name")?;
            if !value.is_finite() {
                return Err("Passive parameters must be finite.".into());
            }
        }
        if passive.is_smic55_mom(&args.pdk_library) {
            if let Some(lf) = passive.params.remove("lf") {
                passive.params.entry("lr".into()).or_insert(lf);
            }
        }
    }

    let pairs = resolve_pairs(
        &graph,
        args.symmetry_pairs.as_deref().unwrap_or_default(),
        &inferred,
    )?;
    let gap = clearance + GAP_MARGIN_UM;
    let mut placements = place_active(&graph, &sizes, &pairs, gap, pair_offset);
    place_passives(&mut placements, &args.on_chip_passives, &args.pdk_library, gap)?;
    let (bbox, overlaps, achieved) = verify_placement(&placements, clearance)?;
    let area = positive((bbox[2] - bbox[0]) * (bbox[3] - bbox[1]), "Placement area")?;
    let pairs: Vec<_> = pairs
        .iter()
        .map(|pair| pair.map(|id| graph.devices[id].name.clone()))
        .collect();
    let error = symmetry_error(&placements, &pairs);
    let mut result = json!({
        "ok": true,
        "device_count": graph.devices.len(),
        "passive_count": args.on_chip_passives.len(),
        "symmetry_pairs": pairs,
        "symmetry_axis_x_um": 0.0,
        "symmetry_error_um": error,
        "overlap_count": overlaps,
        "min_clearance_achieved_um": achieved,
        "total_bbox_um": bbox,
        "area_um2": area,
        "placements": placements,
    });
    if let Some((lib, cell)) = target {
        result["skill_preview"] =
            json!(emit_skill(&args.pdk_library, lib, cell, view, &placements));
    }
    Ok(result)
}

fn emit_skill(
    pdk: &str,
    lib: &str,
    cell: &str,
    view: &str,
    placements: &[Placement<'_>],
) -> String {
    let mut code = String::from(
        r#"; Place on a fresh layout and verify the instantiated PCell envelopes before saving.
procedure(icAgentPlaceParamInst(cv pdk name cell x y orient bounds passive params)
  let((master inst box ll ur center)
    master=dbOpenCellViewByType(pdk cell "layout" "" "r")
    unless(master error("Cannot open layout master %s/%s" pdk cell))
    unwindProtect(
      progn(
        params=foreach(mapcar param params
          let((def kind value)
            def=dbFindProp(master~>parameters car(param))
            unless(def error("Unknown PCell parameter %s for %s" car(param) cell))
            kind=def~>valueType
            value=cadr(param)
            case(kind
              ("float" list(car(param) kind value))
              (("int" "integer")
                unless(value==fix(value) error("Expected an integer for %s/%s" cell car(param)))
                list(car(param) "integer" fix(value)))
              ("string" list(car(param) kind sprintf(nil "%.17g" value)))
              (t error("Unsupported numeric parameter %s/%s (%L)" cell car(param) kind)))))
        inst=dbCreateParamInst(cv master name list(x y) orient 1 params)
        unless(inst && inst~>bBox error("Cannot place instance %s" name))
        when(passive
          ; Passive PCell origins vary. Center the real box in its reserved slot.
          center=centerBox(inst~>bBox)
          inst~>xy=list(x + (x - car(center)) y + (y - cadr(center))))
        box=inst~>bBox
        ll=lowerLeft(box)
        ur=upperRight(box)
        unless(car(ll)>=car(bounds) && cadr(ll)>=cadr(bounds) &&
               car(ur)<=caddr(bounds) && cadr(ur)<=cadddr(bounds)
          error("PCell bounds exceed the placement envelope for %s: %L" name box)))
      dbClose(master))
    inst
  )
)
let((lib cv technology)
"#,
    );
    let [pdk, lib, cell, view] = [pdk, lib, cell, view].map(skill_string);
    write!(
        code,
        r#"  lib=ddGetObj({lib})
  unless(lib error("Target library does not exist"))
  when(ddGetObj({lib} {cell} {view}) error("Target layout already exists"))
  technology={pdk}
  unless(techGetTechLibName(lib)==technology
    unless(techBindTechFile(lib technology) && techGetTechLibName(lib)==technology
      error("Cannot bind target library to %s" technology)))
  cv=dbOpenCellViewByType({lib} {cell} {view} "maskLayout" "w")
  unless(cv error("Cannot open target layout"))
  unwindProtect(
    progn(
"#
    )
    .unwrap();
    for placement in placements {
        let [name, cell] = [placement.name, placement.cell].map(skill_string);
        let orientation = placement.orientation.skill();
        let [x, y] = [placement.x_um, placement.y_um];
        let [left, bottom, right, top] = placement.bbox_um;
        let passive = if matches!(placement.row, Row::Passive) {
            "t"
        } else {
            "nil"
        };
        write!(code,
            "      icAgentPlaceParamInst(cv technology {name} {cell} {x:.17e} {y:.17e} \"{orientation}\"\n        list({left:.17e} {bottom:.17e} {right:.17e} {top:.17e}) {passive} "
        ).unwrap();
        if placement.params.is_empty() {
            code.push_str("nil)\n");
            continue;
        }
        code.push_str("list(");
        for (index, (name, value)) in placement.params.iter().enumerate() {
            if index != 0 {
                code.push(' ');
            }
            write!(code, "list({} {value:.17e})", skill_string(name)).unwrap();
        }
        code.push_str("))\n");
    }
    code.push_str("      unless(dbSave(cv) error(\"Cannot save target layout\")))\n    dbClose(cv))\n  t\n)\n");
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTA: &str = include_str!("../docs/evidence/smic55_opamp_pex/source.cdl");
    const MILLER: &str = include_str!("../docs/evidence/smic55_miller_ota/source.cdl");
    const INVERTER: &str = include_str!(
        "../experiments/cmos_week1_2026_12_05/results/lab/inv_fixed_KMHIBp/source.cdl"
    );

    fn place(args: Value) -> Result<Value, String> {
        run(
            None,
            None,
            serde_json::from_value(args).map_err(|err| err.to_string())?,
        )
    }

    fn args(netlist: &str) -> Value {
        json!({
            "netlist_text": netlist,
            "pdk_library": "smic55llrf_121825",
            "target_library": "TestLayout",
            "target_cell": "candidate",
        })
    }

    fn by_name<'a>(report: &'a Value, name: &str) -> &'a Value {
        report["placements"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == name)
            .unwrap()
    }

    fn number(value: &Value) -> f64 {
        value.as_f64().unwrap()
    }

    fn check_geometry(report: &Value, clearance: f64) {
        assert_eq!(report["ok"], true);
        assert_eq!(report["overlap_count"], 0);
        assert_eq!(report["symmetry_axis_x_um"], 0.0);
        assert_eq!(report["symmetry_error_um"], 0.0);

        let placements = report["placements"].as_array().unwrap();
        assert!(number(&report["min_clearance_achieved_um"]) >= clearance);
        for (index, first) in placements.iter().enumerate() {
            let [l, b, r, t]: [f64; 4] = serde_json::from_value(first["bbox_um"].clone()).unwrap();
            let total = &report["total_bbox_um"];
            assert!(number(&total[0]) <= l && number(&total[1]) <= b);
            assert!(number(&total[2]) >= r && number(&total[3]) >= t);
            for other in &placements[..index] {
                let q = &other["bbox_um"];
                assert!(
                    r + clearance <= number(&q[0])
                        || number(&q[2]) + clearance <= l
                        || t + clearance <= number(&q[1])
                        || number(&q[3]) + clearance <= b,
                    "{} and {} are too close",
                    first["name"],
                    other["name"]
                );
            }
        }
        let total = &report["total_bbox_um"];
        assert_eq!(
            number(&report["area_um2"]),
            (number(&total[2]) - number(&total[0])) * (number(&total[3]) - number(&total[1]))
        );
    }

    fn check_pair(report: &Value, a: &str, b: &str, row: &str) {
        assert!(report["symmetry_pairs"]
            .as_array()
            .unwrap()
            .contains(&json!([a, b])));
        let (left, right) = (by_name(report, a), by_name(report, b));
        assert_eq!(left["row"], row);
        assert_eq!(right["row"], row);
        assert_eq!(left["orientation"], "R0");
        assert_eq!(right["orientation"], "MY");
        assert!(number(&left["x_um"]) < 0.0);
        assert_eq!(number(&left["x_um"]), -number(&right["x_um"]));
        assert_eq!(left["y_um"], right["y_um"]);
        assert_eq!(number(&left["bbox_um"][0]), -number(&right["bbox_um"][2]));
        assert_eq!(number(&left["bbox_um"][2]), -number(&right["bbox_um"][0]));
        assert_eq!(left["bbox_um"][1], right["bbox_um"][1]);
        assert_eq!(left["bbox_um"][3], right["bbox_um"][3]);
    }

    fn check_skill(report: &Value, count: usize) -> &str {
        let skill = report["skill_preview"].as_str().unwrap();
        for call in [
            "techBindTechFile(",
            "dbOpenCellViewByType(",
            "dbCreateParamInst(",
            "dbSave(cv)",
            "dbClose(cv)",
            "dbClose(master)",
            "inst~>bBox",
        ] {
            assert!(skill.contains(call), "Missing {call}");
        }
        assert_eq!(
            skill
                .matches("icAgentPlaceParamInst(cv technology ")
                .count(),
            count
        );
        // Check balanced forms while ignoring strings, escapes, and SKILL line comments.
        let (mut depth, mut quoted, mut escaped, mut comment) = (0, false, false, false);
        for ch in skill.chars() {
            if comment {
                comment = ch != '\n';
            } else if escaped {
                escaped = false;
            } else if quoted {
                escaped = ch == '\\';
                quoted = ch != '"';
            } else {
                match ch {
                    ';' => comment = true,
                    '"' => quoted = true,
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                assert!(depth >= 0);
            }
        }
        assert_eq!(depth, 0);
        assert!(!quoted);
        skill
    }

    #[test]
    fn places_archived_smic55_six_transistor_ota_with_automatic_mirrors() {
        let report = place(args(OTA)).unwrap();
        assert_eq!(report["device_count"], 6);
        assert_eq!(report["passive_count"], 0);
        assert_eq!(report["symmetry_pairs"].as_array().unwrap().len(), 3);
        check_geometry(&report, 2.0);
        check_pair(&report, "MP1", "MP2", "pmos");
        check_pair(&report, "MN1", "MN2", "nmos_signal");
        check_pair(&report, "MNTAIL", "MNREF", "nmos_bias");
        assert!(
            number(&by_name(&report, "MP1")["y_um"]) > number(&by_name(&report, "MN1")["y_um"])
        );
        assert!(
            number(&by_name(&report, "MN1")["y_um"]) > number(&by_name(&report, "MNTAIL")["y_um"])
        );

        let skill = check_skill(&report, 6);
        assert!(skill.contains("\"TestLayout\" \"candidate\" \"layout\" \"maskLayout\""));
        assert_eq!(skill.matches("\"R0\"").count(), 3);
        assert_eq!(skill.matches("\"MY\"").count(), 3);
        for key in ["fw", "l", "fingers"] {
            assert_eq!(skill.matches(&format!("list(\"{key}\" ")).count(), 6);
        }
    }

    #[test]
    fn places_archived_smic55_miller_ota_and_mom_cap_outside_the_rows() {
        let mut input = args(MILLER);
        input["subckt"] = json!("miller_ota_2stage");
        input["target_view"] = json!("layout_candidate");
        input["on_chip_passives"] = json!([{
            "name": "CC", "cell": "mom_2t_ckt", "width_um": 40.3, "height_um": 26.9,
            "params": {"lf": 40e-6, "nf": 135.0, "bm": 1.0, "tm": 4.0}
        }]);
        let report = place(input).unwrap();
        assert_eq!(report["device_count"], 8);
        assert_eq!(report["passive_count"], 1);
        assert_eq!(report["placements"].as_array().unwrap().len(), 9);
        check_geometry(&report, 2.0);
        check_pair(&report, "MP1", "MP2", "pmos");
        check_pair(&report, "MN1", "MN2", "nmos_signal");
        check_pair(&report, "MNTAIL", "MNREF", "nmos_bias");
        assert_eq!(by_name(&report, "MP3")["row"], "pmos");
        assert_eq!(by_name(&report, "MN3")["row"], "nmos_signal");
        let cap = by_name(&report, "CC");
        assert_eq!(cap["row"], "passive");
        assert_eq!(cap["orientation"], "R0");
        assert_eq!(cap["params"]["nf"], 135.0);
        assert!(cap["params"].get("lf").is_none());
        let [left, bottom, right, top]: Bounds =
            serde_json::from_value(cap["bbox_um"].clone()).unwrap();
        assert!((right - left - 41.71).abs() < 1e-9);
        assert!((top - bottom - 29.71).abs() < 1e-9);
        for active in &report["placements"].as_array().unwrap()[..8] {
            assert!(number(&active["bbox_um"][2]) + 2.0 <= number(&cap["bbox_um"][0]));
        }
        let skill = check_skill(&report, 9);
        assert!(skill.contains("\"CC\" \"mom_2t_ckt\""));
        assert!(skill.contains("list(\"lr\" "));
        assert!(skill.contains("\"layout_candidate\" \"maskLayout\""));
    }

    #[test]
    fn predicts_measured_mom_length_and_finger_pitch() {
        for (length, fingers, width, height) in [
            (10e-6, 31, 11.7, 8.9),
            (20e-6, 31, 21.7, 8.9),
            (20e-6, 61, 21.7, 14.9),
            (40e-6, 136, 41.7, 29.9),
        ] {
            let passive: Passive = serde_json::from_value(json!({
                "name": "C", "cell": "mom_2t_ckt", "params": {"lr": length, "nf": fingers},
                "finger_array": {"pitch_um": 0.2, "length_overhead_um": 0.3, "array_overhead_um": 0.1}
            }))
            .unwrap();
            let [w, h] = passive.dimensions_um("smic55llrf_121825").unwrap();
            assert!((w - width).abs() < 1e-9);
            assert!((h - height).abs() < 1e-9);
        }
    }

    #[test]
    fn reserves_clearance_for_rectangular_and_custom_fingered_passives() {
        let mut input = args(OTA);
        input["on_chip_passives"] = json!([
            {"name": "C1", "cell": "rect", "height_um": 5, "params": {"w": 8e-6, "l": 3e-6}},
            {"name": "C2", "cell": "fingers", "params": {"lf": 10e-6, "nf": 4},
             "finger_array": {"pitch_um": 0.5, "length_overhead_um": 1, "array_overhead_um": 0.25}}
        ]);
        let report = place(input.clone()).unwrap();
        check_geometry(&report, 2.0);
        for (name, width, height) in [("C1", 8.01, 5.01), ("C2", 11.01, 1.76)] {
            let [left, bottom, right, top]: Bounds =
                serde_json::from_value(by_name(&report, name)["bbox_um"].clone()).unwrap();
            assert!((right - left - width).abs() < 1e-9);
            assert!((top - bottom - height).abs() < 1e-9);
        }
        input["on_chip_passives"][1]["params"]["nf"] = json!(1.5);
        assert!(place(input).unwrap_err().contains("positive integer nf"));
    }

    #[test]
    fn places_smic110_inverter_pmos_above_nmos() {
        let aliases = INVERTER.replace("MPM0 ", "PM0 ").replace("MNM0 ", "NM0 ");
        for (text, pmos, nmos) in [(INVERTER, "MPM0", "MNM0"), (&aliases, "PM0", "NM0")] {
            let mut input = args(text);
            input["pdk_library"] = json!("smic11mmrf_1233");
            let report = place(input).unwrap();
            assert_eq!(report["device_count"], 2);
            assert_eq!(report["symmetry_pairs"], json!([]));
            check_geometry(&report, 2.0);
            assert!(
                number(&by_name(&report, pmos)["y_um"]) > number(&by_name(&report, nmos)["y_um"])
            );
            assert!(check_skill(&report, 2).contains("\"smic11mmrf_1233\""));
        }
    }

    #[test]
    fn lays_out_multiple_pairs_in_a_row_and_respects_overrides_and_dimensions() {
        let text = "MP1 a b vdd vdd p12ll w=8u l=1u nf=4\n\
                    MP2 b b vdd vdd p12ll w=8u l=1u nf=4\n\
                    MP3 c d vdd vdd p12ll fw=3u l=1u fingers=4\n\
                    MP4 d d vdd vdd p12ll fw=3u l=1u fingers=4";
        let mut input = args(text);
        input["symmetry_pairs"] = json!([["mp2", "mp1"]]);
        input["pair_x_offset_um"] = json!(15.0);
        input["min_clearance_um"] = json!(4.25);
        let report = place(input.clone()).unwrap();
        check_geometry(&report, 4.25);
        check_pair(&report, "MP2", "MP1", "pmos");
        check_pair(&report, "MP3", "MP4", "pmos");
        assert_eq!(by_name(&report, "MP2")["x_um"], -15.0);
        assert!(number(&by_name(&report, "MP4")["x_um"]) > 15.0);
        assert!((number(&by_name(&report, "MP1")["params"]["fw"]) - 2e-6).abs() < 1e-18);
        assert!((number(&by_name(&report, "MP3")["params"]["fw"]) - 3e-6).abs() < 1e-18);
        assert_eq!(by_name(&report, "MP3")["params"]["fingers"], 4.0);

        input["symmetry_pairs"] = json!([["MP1", "MP3"]]);
        let overridden = place(input.clone()).unwrap();
        assert_eq!(overridden["symmetry_pairs"], json!([["MP1", "MP3"]]));
        check_pair(&overridden, "MP1", "MP3", "pmos");
        input["symmetry_pairs"] = json!([]);
        assert_eq!(place(input).unwrap()["symmetry_pairs"], json!([]));
    }

    #[test]
    fn pairwise_verifier_rejects_overlaps_and_insufficient_clearance() {
        let mut placements = [
            Placement {
                name: "one",
                cell: "n12",
                row: Row::NmosSignal,
                orientation: Orientation::R0,
                x_um: 0.0,
                y_um: 0.0,
                bbox_um: [0.0, 0.0, 2.0, 2.0],
                params: BTreeMap::new(),
            },
            Placement {
                name: "two",
                cell: "n12",
                row: Row::NmosSignal,
                orientation: Orientation::R0,
                x_um: 0.0,
                y_um: 0.0,
                bbox_um: [1.0, 1.0, 3.0, 3.0],
                params: BTreeMap::new(),
            },
        ];
        assert!(verify_placement(&placements, 1.0).is_err());
        placements[1].bbox_um = [2.0, 2.0, 4.0, 4.0];
        assert!(verify_placement(&placements, 1.0).is_err());
        placements[1].bbox_um = [3.0, 1.0, 5.0, 3.0];
        assert_eq!(verify_placement(&placements, 1.0).unwrap().2, Some(1.0));
    }

    #[test]
    fn rejects_invalid_arguments_and_unsupported_mos_dimensions() {
        for (key, value, error) in [
            ("min_clearance_um", json!(0), "positive"),
            ("pair_x_offset_um", json!(-2), "positive"),
            ("netlist_path", json!("other.cdl"), "exactly one"),
            ("target_cell", Value::Null, "required"),
            ("pdk_library", json!(" "), "nonblank"),
            ("symmetry_pairs", json!([["MP1"]]), "length"),
            (
                "symmetry_pairs",
                json!([["MP1", "missing"]]),
                "Unknown MOSFET",
            ),
            (
                "symmetry_pairs",
                json!([["MP1", "MN1"]]),
                "same MOS polarity",
            ),
            (
                "symmetry_pairs",
                json!([["MP1", "MP2"], ["MP2", "MP1"]]),
                "reuses",
            ),
            (
                "on_chip_passives",
                json!([{"name":"mp1", "cell":"c", "width_um":2, "height_um":2}]),
                "Duplicate",
            ),
            (
                "on_chip_passives",
                json!([{"name":"C", "cell":"c", "width_um":0, "height_um":2}]),
                "positive",
            ),
            (
                "on_chip_passives",
                json!([{"name":"C", "cell":"c", "width_um":2, "height_um":2, "extra":5}]),
                "unknown field",
            ),
        ] {
            let mut input = args(OTA);
            input[key] = value;
            let actual = place(input).unwrap_err();
            assert!(actual.contains(error), "{key}: {actual}");
        }
        for (line, error) in [
            ("M1 a b c d n12 l=1u", "W or FW"),
            ("M1 a b c d n12 w=1u", "numeric L"),
            ("M1 a b c d n12 w=1u l=1u nf=", "nonnumeric"),
            ("M1 a b c d n12 w=1u l=1u nf=1.5", "integer"),
            ("M1 a b c d n12 w=1u l=1u m=2", "multiplicity"),
            ("M1 a b c d other w=1u l=1u", "polarity"),
        ] {
            let actual = place(args(line)).unwrap_err();
            assert!(actual.contains(error), "{line}: {actual}");
        }
        let single = place(json!({
            "netlist_text": "M1 out in vss vss n12 w=1u l=1u",
            "pdk_library": "test", "emit_skill": false
        }))
        .unwrap();
        assert!(single.get("skill_preview").is_none());
        assert_eq!(single["min_clearance_achieved_um"], Value::Null);
    }
}
