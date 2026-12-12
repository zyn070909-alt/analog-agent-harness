use crate::bridge::skill_string;
use crate::gnn_constraints::named_rail;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt::Write;

const MAX_LAYERS: usize = 8;
const MAX_NETS: usize = 128;
const MAX_PINS: usize = 512;
const DEFAULT_VIA_COST: f64 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    StandardAstar,
    AnalogAware,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
struct Point {
    x: usize,
    y: usize,
    layer: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Net {
    name: String,
    #[serde(default)]
    pins: Vec<Point>,
    #[serde(default)]
    sensitive: bool,
    weight: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Obstacle {
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
    layer: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RouteArgs {
    mode: Mode,
    grid_width: usize,
    grid_height: usize,
    pitch_um: f64,
    nets: Vec<Net>,
    #[serde(default)]
    obstacles: Vec<Obstacle>,
    #[serde(default)]
    symmetry_pairs: Vec<[String; 2]>,
    #[serde(default)]
    sensitive_nets: Vec<String>,
    symmetry_axis_x: Option<f64>,
    via_cost: Option<f64>,
    crosstalk_penalty: Option<f64>,
    symmetry_penalty: Option<f64>,
    #[serde(default)]
    layer_weights: Vec<f64>,
    #[serde(default)]
    net_weights: HashMap<String, f64>,
    #[serde(default)]
    emit_skill: bool,
    #[serde(default)]
    origin_x_um: f64,
    #[serde(default)]
    origin_y_um: f64,
    width_um: Option<f64>,
    min_metal_width_um: Option<f64>,
    power_rail_width_um: Option<f64>,
    min_metal_spacing_um: Option<f64>,
    smic55: Option<OaRoute>,
    smic110: Option<OaRoute>,
}

impl RouteArgs {
    fn has_width_guardrail(&self) -> bool {
        self.min_metal_width_um.is_some() || self.power_rail_width_um.is_some()
    }

    fn port_radius(&self, name: &str) -> f64 {
        if self.has_width_guardrail() {
            PORT_RADIUS.max(self.width_for_net(name) / 2.0)
        } else {
            PORT_RADIUS
        }
    }

    fn width_for_net(&self, name: &str) -> f64 {
        let width = self.width_um.unwrap_or(self.pitch_um / 2.0);
        let rail_width = if named_rail(name) {
            self.power_rail_width_um.unwrap_or(0.0)
        } else {
            0.0
        };
        width
            .max(self.min_metal_width_um.unwrap_or(0.0))
            .max(rail_width)
    }
}

// The OA interface uses transformed layer boxes from virtuoso_extract_pins.
// NW and substrate taps are placement inputs. Their metal access is routed like any other pin.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OaRoute {
    terminals: Vec<Terminal>,
    ports: Vec<Port>,
    taps: Vec<Tap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Terminal {
    net: String,
    instance: String,
    terminal: String,
    shapes: Vec<PinShape>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinShape {
    layer: String,
    bbox_um: [f64; 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Port {
    net: String,
    pin: Point,
    direction: Direction,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Input,
    Output,
    InputOutput,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tap {
    net: String,
    at_um: [f64; 2],
    nwell_bbox_um: Option<[f64; 4]>,
}

#[derive(Clone, Copy)]
struct Rect([f64; 4]);

impl Rect {
    fn check(bounds: [f64; 4]) -> Result<Self, String> {
        let [x1, y1, x2, y2] = bounds;
        if bounds.iter().all(|x| x.is_finite() && x.abs() <= 1e6) && x1 < x2 && y1 < y2 {
            Ok(Self(bounds))
        } else {
            Err("Invalid physical bounding box.".into())
        }
    }

    fn around([x, y]: [f64; 2], r: f64) -> Self {
        Self([x - r, y - r, x + r, y + r])
    }

    fn wire([x, y]: [f64; 2], [u, v]: [f64; 2], r: f64) -> Self {
        Self([x.min(u) - r, y.min(v) - r, x.max(u) + r, y.max(v) + r])
    }

    fn touches(self, other: Self, space: f64) -> bool {
        let [x, y, u, v] = self.0;
        let [a, b, c, d] = other.0;
        x <= c + space && a <= u + space && y <= d + space && b <= v + space
    }

    fn encloses(self, other: Self) -> bool {
        self.0[0] <= other.0[0]
            && self.0[1] <= other.0[1]
            && self.0[2] >= other.0[2]
            && self.0[3] >= other.0[3]
    }

    fn center(self) -> [f64; 2] {
        let [x, y, u, v] = self.0;
        [(x + u) * 0.5, (y + v) * 0.5]
    }

    fn skill(self) -> String {
        self.skill_at_precision(6)
    }

    fn skill_at_precision(self, digits: usize) -> String {
        let [x, y, u, v] = self.0;
        format!("list(list({x:.digits$} {y:.digits$}) list({u:.digits$} {v:.digits$}))")
    }
}

#[derive(Clone, Copy)]
enum OaTechnology {
    Smic55,
    Smic110,
}

impl OaTechnology {
    fn library(self) -> &'static str {
        match self {
            Self::Smic55 => "smic55llrf_121825",
            Self::Smic110 => "smic11mmrf_1233",
        }
    }

    // Conservative metal envelope shared by the gate, stack and body access vias.
    fn via_radius(self) -> f64 {
        match self {
            Self::Smic55 => 0.075,
            Self::Smic110 => 0.15,
        }
    }

    fn clearance(self) -> f64 {
        match self {
            Self::Smic55 => METAL_CLEARANCE,
            Self::Smic110 => 0.16,
        }
    }

    fn label_suffix(self) -> &'static str {
        match self {
            Self::Smic55 => "",
            Self::Smic110 => "TXT",
        }
    }
}

const METAL_CLEARANCE: f64 = 0.08;
const PORT_RADIUS: f64 = 0.09;

struct Reservation {
    net: usize,
    layer: usize,
    rect: Rect,
}

#[derive(Serialize)]
struct DropVia {
    definition: &'static str,
    at_um: [f64; 2],
}

#[derive(Default)]
struct Access {
    segments: Vec<Segment>,
    vias: Vec<DropVia>,
    terminals: Vec<(String, String)>,
    port: Option<Port>,
    wells: Vec<Rect>,
}

struct Physical {
    technology: OaTechnology,
    access: Vec<Access>,
    reserved: Vec<Reservation>,
}

fn dbu(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn physical_name(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 && !value.chars().any(char::is_control)
}

impl Physical {
    fn prepare(args: &mut RouteArgs) -> Result<Option<Self>, String> {
        let (technology, spec) = match (args.smic55.take(), args.smic110.take()) {
            (Some(spec), None) => (OaTechnology::Smic55, spec),
            (None, Some(spec)) => (OaTechnology::Smic110, spec),
            (None, None) => return Ok(None),
            (Some(_), Some(_)) => return Err("Select one OA routing technology.".into()),
        };
        let (default_width, min_pitch, min_half, max_half) = match technology {
            OaTechnology::Smic55 => (0.18, 0.35, 0.05, 0.10),
            OaTechnology::Smic110 => (0.26, 0.5, 0.08, 0.20),
        };
        let half = args.width_um.unwrap_or(default_width) / 2.0;
        args.width_um = Some(half * 2.0);
        if args.pitch_um < min_pitch
            || !(min_half..=max_half).contains(&half)
            || [args.pitch_um, args.origin_x_um, args.origin_y_um, half]
                .iter()
                .any(|&x| (dbu(x) - x).abs() > 1e-9)
        {
            return Err(format!("OA routing needs 1 nm-aligned origin, pitch and half-width, pitch >= {min_pitch} um, and width {}–{} um.", 2.0 * min_half, 2.0 * max_half));
        }
        if [args.min_metal_width_um, args.power_rail_width_um]
            .into_iter()
            .flatten()
            .any(|width| (dbu(width / 2.0) - width / 2.0).abs() > 1e-9)
        {
            return Err("OA minimum and power rail half-widths must align to 1 nm.".into());
        }
        if args.layer_weights.len() > 2
            || args.obstacles.iter().any(|o| o.layer > 1)
            || args
                .nets
                .iter()
                .any(|n| !physical_name(&n.name) || n.pins.iter().any(|p| p.layer > 1))
        {
            return Err(
                "OA routing supports M1 and M2 only and requires valid OA net names.".into(),
            );
        }
        if spec.terminals.len() + spec.taps.len() + spec.ports.len() > MAX_PINS
            || spec
                .terminals
                .iter()
                .any(|t| t.shapes.is_empty() || t.shapes.len() > 64)
        {
            return Err("Invalid count of OA terminals, shapes, ports or taps.".into());
        }
        while args.layer_weights.len() < 2 {
            args.layer_weights
                .push(args.layer_weights.len() as f64 * 0.15);
        }
        let mut physical = Self {
            technology,
            access: (0..args.nets.len()).map(|_| Access::default()).collect(),
            reserved: Vec::new(),
        };
        let names: HashMap<_, _> = args
            .nets
            .iter()
            .enumerate()
            .map(|(i, net)| (net.name.clone(), i))
            .collect();
        let index = |name: &str| {
            names
                .get(name)
                .copied()
                .ok_or_else(|| format!("Unknown OA net {name}."))
        };
        let (ox, oy, pitch) = (args.origin_x_um, args.origin_y_um, args.pitch_um);
        let xy = |p: Point| [dbu(ox + p.x as f64 * pitch), dbu(oy + p.y as f64 * pitch)];
        let mut targets = vec![Vec::<[f64; 2]>::new(); args.nets.len()];
        let mut aa = Vec::new();
        let mut wells = Vec::new();
        let mut shapes = Vec::new();
        let mut seen = HashSet::new();
        for terminal in &spec.terminals {
            let net = index(&terminal.net)?;
            if !physical_name(&terminal.instance)
                || !physical_name(&terminal.terminal)
                || !seen.insert((&terminal.instance, &terminal.terminal))
            {
                return Err("Invalid or repeated OA device terminal.".into());
            }
            let layer = match terminal.terminal.as_str() {
                "G" => "GT",
                "B" => "NW",
                _ => "M1",
            };
            let mut access_shapes = Vec::new();
            for shape in &terminal.shapes {
                let rect = Rect::check(shape.bbox_um)?;
                match shape.layer.as_str() {
                    "M1" | "M2" => physical.reserved.push(Reservation {
                        net,
                        layer: usize::from(shape.layer == "M2"),
                        rect,
                    }),
                    "AA" => aa.push(rect),
                    "NW" => wells.push((net, rect)),
                    _ => {}
                }
                if shape.layer == layer {
                    access_shapes.push(rect);
                }
            }
            if access_shapes.is_empty() {
                return Err(format!(
                    "Missing {layer} geometry for {}/{}.",
                    terminal.instance, terminal.terminal
                ));
            }
            if layer != "NW" {
                let n = access_shapes.len() as f64;
                targets[net].push(
                    access_shapes
                        .iter()
                        .map(|b| b.center())
                        .fold([0.0, 0.0], |[x, y], [a, b]| [x + a / n, y + b / n]),
                );
            }
            shapes.push((net, layer, access_shapes));
        }
        for port in spec.ports {
            let net = index(&port.net)?;
            let pin = port.pin;
            if physical.access[net].port.is_some()
                || pin.layer > 1
                || pin.x >= args.grid_width
                || pin.y >= args.grid_height
            {
                return Err(format!("Invalid or repeated OA port {}.", port.net));
            }
            let at = xy(pin);
            let rect = Rect::around(at, args.port_radius(&port.net));
            if !physical.clear(net, pin.layer, rect) {
                return Err(format!("Port {} overlaps foreign metal.", port.net));
            }
            physical.reserved.push(Reservation {
                net,
                layer: pin.layer,
                rect,
            });
            targets[net].push(at);
            if !args.nets[net].pins.contains(&pin) {
                args.nets[net].pins.push(pin);
            }
            physical.access[net].port = Some(port);
        }
        let target_y = |net: usize, default: f64| {
            let mut ys: Vec<_> = targets[net].iter().map(|p| p[1]).collect();
            ys.sort_by(f64::total_cmp);
            if ys.is_empty() {
                default
            } else {
                (ys[(ys.len() - 1) / 2] + ys[ys.len() / 2]) / 2.0
            }
        };
        for tap in spec.taps {
            let net = index(&tap.net)?;
            let at = tap.at_um.map(dbu);
            let [x, y] = tap.at_um;
            if !x.is_finite()
                || !y.is_finite()
                || (x - at[0]).abs() > 1e-9
                || (y - at[1]).abs() > 1e-9
            {
                return Err("Tap coordinates must lie on the OA database grid.".into());
            }
            let outside_diffusion = aa
                .iter()
                .all(|r| !r.touches(Rect::around(at, 0.06), technology.clearance()));
            let definition = if let Some(bbox) = tap.nwell_bbox_um {
                let well = Rect::check(bbox)?;
                if !well.encloses(Rect::around(at, 0.20))
                    || wells
                        .iter()
                        .any(|&(other, r)| other != net && r.touches(well, 0.0))
                {
                    return Err("Invalid OA N-well tap placement.".into());
                }
                physical.access[net].wells.push(well);
                "M1_NW"
            } else {
                if wells
                    .iter()
                    .any(|&(_, r)| r.touches(Rect::around(at, 0.06), technology.clearance()))
                {
                    return Err("Substrate tap lies near a device N-well.".into());
                }
                "M1_SUB"
            };
            if !outside_diffusion || !physical.add_access(args, net, at, Some(definition)) {
                return Err(format!("No clear tap access on {}.", tap.net));
            }
        }
        for (terminal, (net, layer, boxes)) in spec.terminals.into_iter().zip(shapes) {
            if layer == "NW" {
                if boxes
                    .iter()
                    .any(|&r| !physical.access[net].wells.iter().any(|w| w.touches(r, 0.0)))
                {
                    return Err(format!(
                        "Missing joined N-well tap for {}.",
                        terminal.instance
                    ));
                }
            } else {
                let mut positions = Vec::new();
                for b in boxes {
                    let [x, y] = b.center();
                    if layer == "GT" {
                        positions.push([x, y]);
                    } else {
                        let low = b.0[1] + 0.04;
                        let high = b.0[3] - 0.04;
                        if low <= high {
                            positions.extend([
                                [x, target_y(net, y).clamp(low, high)],
                                [x, low],
                                [x, high],
                            ]);
                        }
                        positions.push([x, y]);
                    }
                }
                positions.sort_by(|a, b| {
                    (a[1] - target_y(net, a[1]))
                        .abs()
                        .total_cmp(&(b[1] - target_y(net, b[1])).abs())
                });
                let gate_via = (layer == "GT").then_some("M1_GT");
                if !positions
                    .into_iter()
                    .any(|p| physical.add_access(args, net, p.map(dbu), gate_via))
                {
                    return Err(format!(
                        "No clear metal access for {}/{}.",
                        terminal.instance, terminal.terminal
                    ));
                }
            }
            physical.access[net]
                .terminals
                .push((terminal.instance, terminal.terminal));
        }
        Ok(Some(physical))
    }

    fn clear(&self, net: usize, layer: usize, rect: Rect) -> bool {
        self.reserved.iter().all(|r| {
            r.net == net || r.layer != layer || !rect.touches(r.rect, self.technology.clearance())
        })
    }

    fn add_access(
        &mut self,
        args: &mut RouteArgs,
        net: usize,
        at: [f64; 2],
        lower_via: Option<&'static str>,
    ) -> bool {
        let via_rect = Rect::around(at, self.technology.via_radius());
        if !self.clear(net, 0, via_rect) || !self.clear(net, 1, via_rect) {
            return false;
        }
        let pitch = args.pitch_um;
        let width = args.width_for_net(&args.nets[net].name) / 2.0;
        let [x, y] = at;
        let fx = (x - args.origin_x_um) / pitch;
        let fy = (y - args.origin_y_um) / pitch;
        if fx < -1.0 || fy < -1.0 || fx > args.grid_width as f64 || fy > args.grid_height as f64 {
            return false;
        }
        let mut options = Vec::new();
        for gy in (fy.round() as i32 - 1).max(0)
            ..=(fy.round() as i32 + 1).min(args.grid_height as i32 - 1)
        {
            for gx in (fx.round() as i32 - 1).max(0)
                ..=(fx.round() as i32 + 1).min(args.grid_width as i32 - 1)
            {
                let point = Point {
                    x: gx as usize,
                    y: gy as usize,
                    layer: 1,
                };
                let u = dbu(args.origin_x_um + gx as f64 * pitch);
                let v = dbu(args.origin_y_um + gy as f64 * pitch);
                options.push(((u - x).abs() + (v - y).abs(), point, [u, v]));
            }
        }
        options.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, pin, [u, v]) in options {
            if args
                .nets
                .iter()
                .enumerate()
                .any(|(i, n)| i != net && n.pins.contains(&pin))
                || args.obstacles.iter().any(|o| {
                    o.layer == 1 && (o.x1..=o.x2).contains(&pin.x) && (o.y1..=o.y2).contains(&pin.y)
                })
            {
                continue;
            }
            for elbow in [[u, y], [x, v]] {
                let edges = [(at, elbow), (elbow, [u, v])];
                if edges
                    .iter()
                    .any(|&(a, b)| !self.clear(net, 1, Rect::wire(a, b, width)))
                {
                    continue;
                }
                for layer in 0..=1 {
                    self.reserved.push(Reservation {
                        net,
                        layer,
                        rect: via_rect,
                    });
                }
                for ([a, b], [c, d]) in edges {
                    if [a, b] != [c, d] {
                        self.reserved.push(Reservation {
                            net,
                            layer: 1,
                            rect: Rect::wire([a, b], [c, d], width),
                        });
                        self.access[net].segments.push(Segment {
                            layer: 1,
                            x1_um: a,
                            y1_um: b,
                            x2_um: c,
                            y2_um: d,
                        });
                    }
                }
                for definition in lower_via.into_iter().chain(["M2_M1"]) {
                    self.access[net].vias.push(DropVia {
                        definition,
                        at_um: at,
                    });
                }
                if !args.nets[net].pins.contains(&pin) {
                    args.nets[net].pins.push(pin);
                }
                return true;
            }
        }
        false
    }
}

struct Grid {
    width: usize,
    height: usize,
    layers: usize,
    blocked: Vec<bool>,
    owner: Vec<Option<usize>>,
}

impl Grid {
    fn contains(&self, point: Point) -> bool {
        point.x < self.width && point.y < self.height && point.layer < self.layers
    }

    fn id(&self, point: Point) -> usize {
        (point.layer * self.height + point.y) * self.width + point.x
    }

    fn point(&self, id: usize) -> Point {
        Point {
            x: id % self.width,
            y: (id / self.width) % self.height,
            layer: (id / self.width) / self.height,
        }
    }

    fn planar(&self, point: Point) -> impl Iterator<Item = usize> + '_ {
        let id = self.id(point);
        [
            (point.x > 0).then(|| id - 1),
            (point.x + 1 < self.width).then(|| id + 1),
            (point.y > 0).then(|| id - self.width),
            (point.y + 1 < self.height).then(|| id + self.width),
        ]
        .into_iter()
        .flatten()
    }

    fn neighbors(&self, point: Point) -> impl Iterator<Item = usize> + '_ {
        let id = self.id(point);
        let plane = self.width * self.height;
        self.planar(point).chain(
            [
                (point.layer > 0).then(|| id - plane),
                (point.layer + 1 < self.layers).then(|| id + plane),
            ]
            .into_iter()
            .flatten(),
        )
    }

    fn mirror(&self, id: usize, axis_twice: usize) -> Option<usize> {
        let point = self.point(id);
        let x = axis_twice.checked_sub(point.x)?;
        (x < self.width).then(|| self.id(Point { x, ..point }))
    }
}

struct Costs {
    analog: bool,
    via: f64,
    coupling: f64,
    symmetry: f64,
    layer: Vec<f64>,
    net: Vec<f64>,
}

fn validate_range(name: &str, value: f64, min: f64, max: f64) -> Result<(), String> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(format!("{name} must be between {min} and {max}."))
    }
}

struct Router {
    args: RouteArgs,
    grid: Grid,
    costs: Costs,
    axis_twice: usize,
    partners: Vec<Option<usize>>,
    routes: Vec<Option<RoutedNet>>,
    physical: Option<Physical>,
}

impl Router {
    fn new(mut args: RouteArgs) -> Result<Self, String> {
        let sensitive: HashSet<_> = args.sensitive_nets.iter().map(String::as_str).collect();
        let mut recognized_sensitive = 0;
        for net in &mut args.nets {
            if sensitive.contains(net.name.as_str()) {
                net.sensitive = true;
                recognized_sensitive += 1;
            }
        }
        if recognized_sensitive < sensitive.len() {
            return Err("sensitive_nets references an unknown net.".into());
        }
        if !(4..=200).contains(&args.grid_width) || !(4..=200).contains(&args.grid_height) {
            return Err("Grid width and height must be between 4 and 200.".into());
        }
        if args.nets.is_empty() || args.nets.len() > MAX_NETS {
            return Err(format!("Provide between 1 and {MAX_NETS} nets."));
        }
        validate_range("pitch_um", args.pitch_um, 0.000001, 10000.0)?;
        validate_range("origin_x_um", args.origin_x_um, -1e6, 1e6)?;
        validate_range("origin_y_um", args.origin_y_um, -1e6, 1e6)?;
        for (name, width) in [
            ("width_um", args.width_um),
            ("min_metal_width_um", args.min_metal_width_um),
            ("power_rail_width_um", args.power_rail_width_um),
        ] {
            if width.is_some_and(|width| !(0.0000005..args.pitch_um).contains(&width)) {
                return Err(format!(
                    "{name} must be at least 0.0000005 and strictly below pitch_um."
                ));
            }
        }
        if args
            .min_metal_spacing_um
            .is_some_and(|spacing| !spacing.is_finite() || spacing < 0.0)
        {
            return Err("min_metal_spacing_um must be finite and nonnegative.".into());
        }
        let physical = Physical::prepare(&mut args)?;
        let mut names = HashMap::new();
        let mut weights = Vec::new();
        let mut layers = args.layer_weights.len().max(1);
        let mut pin_count = 0;
        for (index, net) in args.nets.iter().enumerate() {
            if net.name.trim().is_empty() || net.name.len() > 128 {
                return Err("Net names must be nonblank and at most 128 bytes.".into());
            }
            if names.insert(net.name.as_str(), index).is_some() {
                return Err(format!("Duplicate net name: {}.", net.name));
            }
            pin_count += net.pins.len();
            if net.pins.len() < if physical.is_some() { 1 } else { 2 } || pin_count > MAX_PINS {
                return Err(format!(
                    "Each net needs at least one SMIC55 or two abstract grid pins, with at most {MAX_PINS} pins overall."
                ));
            }
            for point in &net.pins {
                layers = layers.max(point.layer.saturating_add(1));
            }
            if let Some(weight) = net.weight {
                validate_range("weight", weight, 0.0, 100.0)?;
            }
            let weight = args
                .net_weights
                .get(&net.name)
                .copied()
                .or(net.weight)
                .unwrap_or(1.0);
            validate_range("net_weights", weight, 0.0, 100.0)?;
            weights.push(weight);
        }
        if args
            .net_weights
            .keys()
            .any(|name| !names.contains_key(name.as_str()))
        {
            return Err("net_weights references an unknown net.".into());
        }
        for obstacle in &args.obstacles {
            layers = layers.max(obstacle.layer.saturating_add(1));
        }
        if layers > MAX_LAYERS {
            return Err(format!("At most {MAX_LAYERS} layers are supported."));
        }
        let mut partners = vec![None; args.nets.len()];
        for [first, second] in &args.symmetry_pairs {
            let Some((&first, &second)) = names.get(first.as_str()).zip(names.get(second.as_str()))
            else {
                return Err("symmetry_pairs references an unknown net.".into());
            };
            if first == second || partners[first].is_some() || partners[second].is_some() {
                return Err(
                    "Each symmetry pair needs two distinct nets with no other partner.".into(),
                );
            }
            partners[first] = Some(second);
            partners[second] = Some(first);
        }
        let max_x = (args.grid_width - 1) as f64;
        let axis = args.symmetry_axis_x.unwrap_or(max_x / 2.0);
        validate_range("symmetry_axis_x", axis, 0.0, max_x)?;
        if (2.0 * axis).fract() != 0.0 {
            return Err(
                "symmetry_axis_x must fall on a grid column or halfway between columns.".into(),
            );
        }
        let analog = args.mode == Mode::AnalogAware;
        let via_cost = args
            .via_cost
            .unwrap_or(if analog { DEFAULT_VIA_COST } else { 1.0 });
        let coupling = args
            .crosstalk_penalty
            .unwrap_or(if analog { 3.0 } else { 0.0 });
        let symmetry = args
            .symmetry_penalty
            .unwrap_or(if analog { 2.5 } else { 0.0 });
        validate_range("via_cost", via_cost, 1.0, 1000.0)?;
        validate_range("crosstalk_penalty", coupling, 0.0, 1000.0)?;
        validate_range("symmetry_penalty", symmetry, 0.0, 1000.0)?;
        for &weight in &args.layer_weights {
            validate_range("layer_weights", weight, 0.0, 100.0)?;
        }
        let costs = Costs {
            analog,
            via: via_cost,
            coupling,
            symmetry,
            layer: (0..layers)
                .map(|layer| {
                    args.layer_weights
                        .get(layer)
                        .copied()
                        .unwrap_or(layer as f64 * 0.15)
                })
                .collect(),
            net: weights,
        };
        let size = args.grid_width * args.grid_height * layers;
        let mut grid = Grid {
            width: args.grid_width,
            height: args.grid_height,
            layers,
            blocked: vec![false; size],
            owner: vec![None; size],
        };
        for obstacle in &args.obstacles {
            let end = Point {
                x: obstacle.x2,
                y: obstacle.y2,
                layer: obstacle.layer,
            };
            if !grid.contains(end) || obstacle.x1 > obstacle.x2 || obstacle.y1 > obstacle.y2 {
                return Err("Obstacle bounds must be ordered and inside the grid.".into());
            }
            for y in obstacle.y1..=obstacle.y2 {
                for x in obstacle.x1..=obstacle.x2 {
                    let id = grid.id(Point {
                        x,
                        y,
                        layer: obstacle.layer,
                    });
                    grid.blocked[id] = true;
                }
            }
        }
        for (index, net) in args.nets.iter().enumerate() {
            let mut pins = HashSet::new();
            for &point in &net.pins {
                if !grid.contains(point) {
                    return Err(format!("Pin on {} is outside the grid.", net.name));
                }
                let id = grid.id(point);
                if grid.blocked[id] || grid.owner[id].is_some() || !pins.insert(id) {
                    return Err(format!(
                        "Pin on {} overlaps an obstacle or another pin.",
                        net.name
                    ));
                }
                grid.owner[id] = Some(index);
            }
        }
        Ok(Self {
            routes: (0..args.nets.len()).map(|_| None).collect(),
            args,
            grid,
            costs,
            axis_twice: (2.0 * axis) as usize,
            partners,
            physical,
        })
    }

    fn step_cost(&self, net: usize, point: Point, next: usize, mirror: &HashSet<usize>) -> f64 {
        let dest = self.grid.point(next);
        let via = point.layer != dest.layer;
        if !self.costs.analog {
            let crowded = self
                .grid
                .planar(dest)
                .any(|id| self.grid.owner[id].is_some_and(|owner| owner != net));
            return if via { self.costs.via } else { 1.0 } + if crowded { 0.05 } else { 0.0 };
        }
        let coupling_neighbors = self
            .grid
            .planar(dest)
            .filter(|&id| {
                self.grid.owner[id].is_some_and(|owner| {
                    owner != net
                        && (self.args.nets[net].sensitive || self.args.nets[owner].sensitive)
                })
            })
            .count();
        let parasitic = if via {
            self.costs.via - 1.0
        } else {
            self.costs.layer[dest.layer]
        };
        let symmetry = if mirror.is_empty() || mirror.contains(&next) {
            0.0
        } else {
            self.costs.symmetry
        };
        1.0 + self.costs.net[net] * parasitic
            + coupling_neighbors as f64 * self.costs.coupling
            + symmetry
    }

    fn connect(
        &self,
        net: usize,
        start: usize,
        tree: &RoutedNet,
        mirror: &HashSet<usize>,
    ) -> Option<Vec<usize>> {
        let mut low = self.grid.point(start);
        let mut high = low;
        for (index, &id) in tree.nodes.iter().enumerate() {
            let p = self.grid.point(id);
            if index == 0 {
                low = p;
                high = p;
            }
            low = Point {
                x: low.x.min(p.x),
                y: low.y.min(p.y),
                layer: low.layer.min(p.layer),
            };
            high = Point {
                x: high.x.max(p.x),
                y: high.y.max(p.y),
                layer: high.layer.max(p.layer),
            };
        }
        // Distance to the tree's bounding box lower-bounds distance to every tree node.
        let heuristic = |p: Point| {
            let gap = |v: usize, lo: usize, hi: usize| lo.saturating_sub(v) + v.saturating_sub(hi);
            (gap(p.x, low.x, high.x)
                + gap(p.y, low.y, high.y)
                + gap(p.layer, low.layer, high.layer)) as f64
        };
        let mut queue = BinaryHeap::new();
        let mut costs = vec![f64::INFINITY; self.grid.owner.len()];
        let mut parent = vec![usize::MAX; costs.len()];
        costs[start] = 0.0;
        queue.push(Entry {
            id: start,
            cost: 0.0,
            estimate: heuristic(self.grid.point(start)),
        });
        while let Some(entry) = queue.pop() {
            if entry.cost > costs[entry.id] {
                continue;
            }
            if tree.nodes.contains(&entry.id) {
                let mut path = vec![entry.id];
                while *path.last()? != start {
                    path.push(parent[*path.last()?]);
                }
                return Some(path);
            }
            let point = self.grid.point(entry.id);
            for next in self.grid.neighbors(point) {
                if self.grid.blocked[next]
                    || self.grid.owner[next].is_some_and(|owner| owner != net)
                {
                    continue;
                }
                if let Some(physical) = &self.physical {
                    let dest = self.grid.point(next);
                    let (x, y) = self.xy(point);
                    let (u, v) = self.xy(dest);
                    if point.layer == dest.layer {
                        let rect = Rect::wire(
                            [x, y],
                            [u, v],
                            self.args.width_for_net(&self.args.nets[net].name) / 2.0,
                        );
                        if !physical.clear(net, point.layer, rect) {
                            continue;
                        }
                    } else {
                        let rect = Rect::around([x, y], physical.technology.via_radius());
                        if !physical.clear(net, point.layer, rect)
                            || !physical.clear(net, dest.layer, rect)
                        {
                            continue;
                        }
                    }
                }
                let cost = entry.cost + self.step_cost(net, point, next, mirror);
                if cost < costs[next] {
                    costs[next] = cost;
                    parent[next] = entry.id;
                    queue.push(Entry {
                        id: next,
                        cost,
                        estimate: cost + heuristic(self.grid.point(next)),
                    });
                }
            }
        }
        None
    }

    fn route_net(&self, net: usize) -> Option<RoutedNet> {
        let mut pins = self.args.nets[net]
            .pins
            .iter()
            .map(|&pin| self.grid.id(pin));
        let mut tree = RoutedNet {
            nodes: HashSet::from([pins.next()?]),
            branches: Vec::new(),
        };
        let mirror = self.partners[net]
            .and_then(|partner| self.routes[partner].as_ref())
            .map(|route| {
                route
                    .nodes
                    .iter()
                    .filter_map(|&id| self.grid.mirror(id, self.axis_twice))
                    .collect()
            })
            .unwrap_or_default();
        for pin in pins {
            if !tree.nodes.contains(&pin) {
                let path = self.connect(net, pin, &tree, &mirror)?;
                tree.nodes.extend(path.iter().copied());
                tree.branches.push(path);
            }
        }
        Some(tree)
    }

    fn finish(mut self) -> Value {
        let mut order: Vec<_> = (0..self.routes.len()).collect();
        if self.costs.analog {
            order.sort_by(|&a, &b| self.costs.net[b].total_cmp(&self.costs.net[a]));
        }
        let mut failed_nets = Vec::new();
        for net in order {
            if let Some(route) = self.route_net(net) {
                for &id in &route.nodes {
                    self.grid.owner[id] = Some(net);
                }
                self.routes[net] = Some(route);
            } else {
                failed_nets.push(&self.args.nets[net].name);
            }
        }

        let mut total_wirelength_um = 0.0;
        let mut total_vias = 0;
        let mut crosstalk_adjacencies = 0;
        let mut mismatch_nodes = 0;
        let mut parasitic_cost_score = 0.0;
        let mut nets = Vec::new();
        for (index, route) in self.routes.iter().enumerate() {
            let Some(route) = route else { continue };
            let mut output = NetOutput {
                name: &self.args.nets[index].name,
                width_um: self
                    .args
                    .has_width_guardrail()
                    .then(|| self.args.width_for_net(&self.args.nets[index].name)),
                wirelength_um: 0.0,
                vias: 0,
                segments: Vec::new(),
                via_points: Vec::new(),
                pin_access_vias: &[],
            };
            if let Some(other) = self.partners[index]
                .filter(|&other| other > index)
                .and_then(|other| self.routes[other].as_ref())
            {
                let matched = route
                    .nodes
                    .iter()
                    .filter(|&&id| {
                        self.grid
                            .mirror(id, self.axis_twice)
                            .is_some_and(|mirrored| other.nodes.contains(&mirrored))
                    })
                    .count();
                mismatch_nodes += route.nodes.len() + other.nodes.len() - 2 * matched;
            }
            for &id in &route.nodes {
                crosstalk_adjacencies += self
                    .grid
                    .planar(self.grid.point(id))
                    .filter(|&next| {
                        self.grid.owner[next].is_some_and(|other| {
                            other > index
                                && self.routes[other].is_some()
                                && (self.args.nets[index].sensitive
                                    || self.args.nets[other].sensitive)
                        })
                    })
                    .count();
            }
            let mut wire_steps = 0;
            let mut parasitic = 0.0;
            for branch in &route.branches {
                let mut straight = None;
                for edge in branch.windows(2) {
                    let from = self.grid.point(edge[0]);
                    let to = self.grid.point(edge[1]);
                    if from.layer != to.layer {
                        self.flush_segment(&mut output.segments, &mut straight);
                        let (x, y) = self.xy(from);
                        output.via_points.push(Via {
                            x_um: x,
                            y_um: y,
                            from_layer: from.layer,
                            to_layer: to.layer,
                        });
                    } else {
                        wire_steps += 1;
                        parasitic += (1.0 + self.costs.layer[to.layer]) * self.args.pitch_um;
                        if straight.is_some_and(|(start, end): (Point, Point)| {
                            (start.x == end.x) != (from.x == to.x)
                        }) {
                            self.flush_segment(&mut output.segments, &mut straight);
                        }
                        let start = straight.map_or(from, |(start, _)| start);
                        straight = Some((start, to));
                    }
                }
                self.flush_segment(&mut output.segments, &mut straight);
            }
            output.vias = output.via_points.len();
            output.wirelength_um = wire_steps as f64 * self.args.pitch_um;
            if let Some(physical) = &self.physical {
                let access = &physical.access[index];
                output.pin_access_vias = &access.vias;
                output.vias += access.vias.len();
                for segment in &access.segments {
                    let distance = (segment.x2_um - segment.x1_um).abs()
                        + (segment.y2_um - segment.y1_um).abs();
                    output.wirelength_um += distance;
                    parasitic += (1.0 + self.costs.layer[segment.layer]) * distance;
                }
                output.segments.extend(access.segments.iter().copied());
            }
            // Routing weights are included in the score if supplied.
            parasitic_cost_score +=
                self.costs.net[index] * (parasitic + DEFAULT_VIA_COST * output.vias as f64);
            total_wirelength_um += output.wirelength_um;
            total_vias += output.vias;
            nets.push(output);
        }
        let violations = self
            .args
            .min_metal_spacing_um
            .map_or_else(Vec::new, |spacing| {
                spacing_violations(&nets, spacing, |name| self.args.width_for_net(name))
            });
        let skill = (self.args.emit_skill
            && violations.is_empty()
            && (self.physical.is_none() || failed_nets.is_empty()))
        .then(|| self.skill_preview(&nets));
        let mut result = json!({
            "ok": failed_nets.is_empty() && violations.is_empty(), "mode": self.args.mode,
            "routed_count": nets.len(), "failed_nets": failed_nets,
            "drc_spacing_violations": violations,
            "metrics": {
                "total_wirelength_um": total_wirelength_um, "total_vias": total_vias,
                "crosstalk_adjacencies": crosstalk_adjacencies,
                "symmetry_mismatch_um": mismatch_nodes as f64 * self.args.pitch_um,
                "parasitic_cost_score": parasitic_cost_score,
            },
            "nets": nets,
        });
        if let Some(skill) = skill {
            result["skill_preview"] = json!(skill);
        }
        result
    }

    fn xy(&self, p: Point) -> (f64, f64) {
        (
            self.args.origin_x_um + p.x as f64 * self.args.pitch_um,
            self.args.origin_y_um + p.y as f64 * self.args.pitch_um,
        )
    }

    fn flush_segment(&self, segments: &mut Vec<Segment>, straight: &mut Option<(Point, Point)>) {
        if let Some((from, to)) = straight.take() {
            let (x1_um, y1_um) = self.xy(from);
            let (x2_um, y2_um) = self.xy(to);
            segments.push(Segment {
                layer: from.layer,
                x1_um,
                y1_um,
                x2_um,
                y2_um,
            });
        }
    }

    fn skill_preview(&self, nets: &[NetOutput<'_>]) -> String {
        if let Some(physical) = &self.physical {
            return self.oa_skill(nets, physical);
        }
        let mut skill = String::from(
            "; Evaluate this procedure, then call icAgentDrawAnalogRoute(candidateCv)\n\
             ; Metal drawing only. Use the via coordinates with the candidate's PDK via definitions.\n\
             procedure(icAgentDrawAnalogRoute(cv)\n",
        );
        for net in nets {
            let width = self.args.width_for_net(net.name);
            for segment in &net.segments {
                let layer = segment.layer + 1;
                if self.args.min_metal_spacing_um.is_some() {
                    let bounds = segment.bounds(width).skill_at_precision(12);
                    writeln!(
                        skill,
                        "  dbCreateRect(cv list(\"M{layer}\" \"drawing\") {bounds})"
                    )
                    .unwrap();
                    continue;
                }
                writeln!(skill, "  dbCreatePath(cv list(\"M{layer}\" \"drawing\") list(list({:.12} {:.12}) list({:.12} {:.12})) {width:.12})",
                    segment.x1_um, segment.y1_um, segment.x2_um, segment.y2_um).unwrap();
            }
            for via in &net.via_points {
                writeln!(
                    skill,
                    "  ; Via M{} to M{} at {:.12} {:.12}",
                    via.from_layer + 1,
                    via.to_layer + 1,
                    via.x_um,
                    via.y_um
                )
                .unwrap();
            }
        }
        skill.push_str("  t\n)\n");
        skill
    }

    fn oa_skill(&self, nets: &[NetOutput<'_>], physical: &Physical) -> String {
        let mut skill = String::from(
            r#"; Apply once to a freshly placed OA candidate, then save and reopen it.
procedure(icAgentSmic55Rect(cv net layer box)
 let((fig)
  fig=dbCreateRect(cv list(layer "drawing") box)
  unless(fig error("Cannot create route metal for %s" net~>name))
  dbAddFigToNet(fig net)
  fig
 )
)
procedure(icAgentSmic55Via(cv tf name xy)
 unless(dbCreateVia(cv techFindViaDefByName(tf name) xy "R0")
  error("Cannot create via %s at %L" name xy))
)
procedure(icAgentDrawAnalogRoute(cv)
 let((tf net inst term fig xy)
  unless(cv && null(cv~>shapes) && null(cv~>vias) && null(cv~>nets)
   error("Expected a freshly placed candidate cellview"))
  tf=techGetTechFile(cv)
"#,
        );
        writeln!(
            skill,
            "  unless(tf && tf~>libName=={} error(\"Unexpected routing technology\"))",
            skill_string(physical.technology.library())
        )
        .unwrap();
        skill.push_str(
            "  foreach(name list(\"M1_GT\" \"M2_M1\" \"M1_NW\" \"M1_SUB\")\n   unless(techFindViaDefByName(tf name) error(\"Missing via definition %s\" name)))\n",
        );
        for (net, access) in nets.iter().zip(&physical.access) {
            let width = self.args.width_for_net(net.name);
            let name = skill_string(net.name);
            writeln!(skill, "  net=dbMakeNet(cv {name})").unwrap();
            for (instance, terminal) in &access.terminals {
                writeln!(
                    skill,
                    "  inst=dbFindAnyInstByName(cv {})",
                    skill_string(instance)
                )
                .unwrap();
                writeln!(
                    skill,
                    "  term=and(inst dbFindTermByName(inst~>master {}))",
                    skill_string(terminal)
                )
                .unwrap();
                writeln!(skill, "  unless(term && dbCreateInstTerm(net inst term) error(\"Cannot bind OA instance terminal\"))").unwrap();
            }
            for &well in &access.wells {
                writeln!(skill, "  icAgentSmic55Rect(cv net \"NW\" {})", well.skill()).unwrap();
            }
            for s in &net.segments {
                let bounds = s.bounds(width).skill();
                writeln!(
                    skill,
                    "  icAgentSmic55Rect(cv net \"M{}\" {bounds})",
                    s.layer + 1
                )
                .unwrap();
            }
            for via in &net.via_points {
                writeln!(
                    skill,
                    "  icAgentSmic55Via(cv tf \"M2_M1\" list({:.6} {:.6}))",
                    via.x_um, via.y_um
                )
                .unwrap();
            }
            for via in &access.vias {
                let [x, y] = via.at_um;
                writeln!(
                    skill,
                    "  icAgentSmic55Via(cv tf \"{}\" list({x:.6} {y:.6}))",
                    via.definition
                )
                .unwrap();
            }
            if let Some(port) = &access.port {
                let (x, y) = self.xy(port.pin);
                let layer = port.pin.layer + 1;
                let bbox = Rect::around([x, y], self.args.port_radius(net.name)).skill();
                let direction = match port.direction {
                    Direction::Input => "input",
                    Direction::Output => "output",
                    Direction::InputOutput => "inputOutput",
                };
                writeln!(skill, "  xy=list({x:.6} {y:.6})").unwrap();
                writeln!(skill, "  fig=icAgentSmic55Rect(cv net \"M{layer}\" {bbox})").unwrap();
                writeln!(skill, "  term=dbCreateTerm(net {name} \"{direction}\")").unwrap();
                writeln!(skill, "  unless(term && dbCreatePin(net fig {name} term) error(\"Cannot create OA port\"))").unwrap();
                let label_layer = format!("M{layer}{}", physical.technology.label_suffix());
                writeln!(skill, "  unless(dbCreateLabel(cv list(\"{label_layer}\" \"drawing\") xy {name} \"centerLeft\" \"R0\" \"stick\" 0.42) error(\"Cannot create OA port label\"))").unwrap();
            }
        }
        skill.push_str("  t\n )\n)\n");
        skill
    }
}

#[derive(Serialize)]
struct NetOutput<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    width_um: Option<f64>,
    wirelength_um: f64,
    vias: usize,
    segments: Vec<Segment>,
    via_points: Vec<Via>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pin_access_vias: &'a [DropVia],
}

#[derive(Clone, Copy, Serialize)]
struct Segment {
    layer: usize,
    x1_um: f64,
    y1_um: f64,
    x2_um: f64,
    y2_um: f64,
}

impl Segment {
    fn bounds(&self, width: f64) -> Rect {
        Rect::wire(
            [self.x1_um, self.y1_um],
            [self.x2_um, self.y2_um],
            width / 2.0,
        )
    }
}

#[derive(Serialize)]
struct SpacingViolation<'a> {
    layer: usize,
    nets: [&'a str; 2],
    segment_indices: [usize; 2],
    clearance_um: f64,
    required_um: f64,
}

fn spacing_violations<'a>(
    nets: &[NetOutput<'a>],
    required_um: f64,
    width_for_net: impl Fn(&str) -> f64,
) -> Vec<SpacingViolation<'a>> {
    if required_um == 0.0 {
        return Vec::new();
    }
    let mut layers: [Vec<_>; MAX_LAYERS] = std::array::from_fn(|_| Vec::new());
    for (net_index, net) in nets.iter().enumerate() {
        let width = width_for_net(net.name);
        for (index, segment) in net.segments.iter().enumerate() {
            layers[segment.layer].push((net_index, index, segment.bounds(width)));
        }
    }
    let mut violations = Vec::new();
    for (layer, segments) in layers.iter_mut().enumerate() {
        segments.sort_by(|a, b| a.2 .0[0].total_cmp(&b.2 .0[0]));
        for (i, &(net_a, seg_a, Rect([left, bottom, right, top]))) in segments.iter().enumerate() {
            for &(net_b, seg_b, Rect([x1, y1, x2, y2])) in &segments[i + 1..] {
                if x1 - right >= required_um {
                    break;
                }
                if net_a == net_b {
                    continue;
                }
                let dx = (x1 - right).max(left - x2).max(0.0);
                let dy = (y1 - top).max(bottom - y2).max(0.0);
                let clearance_um = dx.hypot(dy);
                // Coordinate subtraction can round an exact match below the limit.
                let coordinate_scale = [left, bottom, right, top, x1, y1, x2, y2]
                    .into_iter()
                    .map(f64::abs)
                    .fold(required_um, f64::max);
                if required_um - clearance_um > 4.0 * f64::EPSILON * coordinate_scale {
                    violations.push(SpacingViolation {
                        layer,
                        nets: [nets[net_a].name, nets[net_b].name],
                        segment_indices: [seg_a, seg_b],
                        clearance_um,
                        required_um,
                    });
                }
            }
        }
    }
    violations
}

#[derive(Serialize)]
struct Via {
    x_um: f64,
    y_um: f64,
    from_layer: usize,
    to_layer: usize,
}

struct RoutedNet {
    nodes: HashSet<usize>,
    branches: Vec<Vec<usize>>,
}

#[derive(PartialEq)]
struct Entry {
    id: usize,
    cost: f64,
    estimate: f64,
}

impl Eq for Entry {}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .total_cmp(&self.estimate)
            .then_with(|| self.cost.total_cmp(&other.cost))
            .then_with(|| other.id.cmp(&self.id))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(crate) fn route(args: RouteArgs) -> Result<Value, String> {
    Ok(Router::new(args)?.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(x: usize, y: usize, layer: usize) -> Value {
        json!({"x": x, "y": y, "layer": layer})
    }

    fn run(args: Value) -> Value {
        route(serde_json::from_value(args).unwrap()).unwrap()
    }

    #[test]
    fn detours_around_obstacles_and_connects_all_pins() {
        let output = run(json!({
            "mode": "standard_astar", "grid_width": 7, "grid_height": 7, "pitch_um": 1.0,
            "nets":[{"name":"a","pins":[pin(1,3,0), pin(5,3,0), pin(1,2,0)]}],
            "obstacles":[{"x1":3,"x2":3,"y1":2,"y2":4,"layer":0}]
        }));
        assert_eq!(output["ok"], true);
        assert_eq!(output["metrics"]["total_wirelength_um"], 8.0);
        assert_eq!(output["metrics"]["total_vias"], 0);
        for s in output["nets"][0]["segments"].as_array().unwrap() {
            let x = [s["x1_um"].as_f64().unwrap(), s["x2_um"].as_f64().unwrap()];
            let y = [s["y1_um"].as_f64().unwrap(), s["y2_um"].as_f64().unwrap()];
            assert!(
                x[0].max(x[1]) < 3.0
                    || x[0].min(x[1]) > 3.0
                    || y[0].max(y[1]) < 2.0
                    || y[0].min(y[1]) > 4.0
            );
        }
    }

    #[test]
    fn uses_stacked_vias_and_emits_metal_with_physical_coordinates() {
        let output = run(json!({
            "mode":"analog_aware","grid_width":5,"grid_height":5,"pitch_um":0.25,
            "nets":[{"name":"a","pins":[pin(1,2,0), pin(3,2,2)]}],
            "emit_skill":true,"origin_x_um":1.0,"origin_y_um":-2.0,"width_um":0.125
        }));
        assert_eq!(output["ok"], true);
        assert_eq!(output["metrics"]["total_vias"], 2);
        assert_eq!(output["metrics"]["total_wirelength_um"], 0.5);
        let vias = output["nets"][0]["via_points"].as_array().unwrap();
        assert!(vias.iter().all(|via| via["y_um"] == -1.5));
        let skill = output["skill_preview"].as_str().unwrap();
        assert!(skill.contains("procedure(icAgentDrawAnalogRoute(cv)"));
        assert!(skill.contains("dbCreatePath(cv list(\"M1\" \"drawing\")"));
        assert!(skill.contains("1.250000000000 -1.500000000000"));
        assert!(skill.contains("0.125000000000"));
        assert!(skill.contains("; Via M1 to M2"));
    }

    #[test]
    fn reserves_foreign_pins_and_never_shares_a_node_between_nets() {
        let args = json!({
            "mode":"standard_astar","grid_width":5,"grid_height":5,"pitch_um":1.0,
            "nets":[{"name":"a","pins":[pin(0,2,0),pin(4,2,0)]},
                    {"name":"b","pins":[pin(2,0,0),pin(2,4,0)]}]
        });
        let single_layer = run(args.clone());
        assert_eq!(single_layer["ok"], false);
        assert_eq!(single_layer["failed_nets"], json!(["b"]));
        assert!(single_layer.get("skill_preview").is_none());

        let mut args = args;
        args["layer_weights"] = json!([0.0, 0.15]);
        let output = run(args);
        assert_eq!(output["ok"], true);
        assert_eq!(output["metrics"]["total_vias"], 2);
        let mut owners = HashMap::new();
        for (index, net) in output["nets"].as_array().unwrap().iter().enumerate() {
            let n = |value: &Value| value.as_f64().unwrap() as usize;
            let mut claim = |x, y, layer| {
                assert!(owners
                    .insert((x, y, layer), index)
                    .is_none_or(|previous| previous == index));
            };
            for s in net["segments"].as_array().unwrap() {
                let (x1, x2, y1, y2) = (
                    n(&s["x1_um"]),
                    n(&s["x2_um"]),
                    n(&s["y1_um"]),
                    n(&s["y2_um"]),
                );
                for x in x1.min(x2)..=x1.max(x2) {
                    for y in y1.min(y2)..=y1.max(y2) {
                        claim(x, y, n(&s["layer"]));
                    }
                }
            }
            for via in net["via_points"].as_array().unwrap() {
                for layer in ["from_layer", "to_layer"] {
                    claim(n(&via["x_um"]), n(&via["y_um"]), n(&via[layer]));
                }
            }
        }
    }

    #[test]
    fn failed_multipin_net_does_not_commit_partial_wires() {
        let output = run(json!({
            "mode":"standard_astar","grid_width":7,"grid_height":7,"pitch_um":1.0,
            "nets":[{"name":"fail","pins":[pin(0,2,0),pin(4,2,0),pin(6,2,0)]},
                    {"name":"pass","pins":[pin(2,0,0),pin(2,6,0)]}],
            "obstacles":[{"x1":5,"x2":5,"y1":0,"y2":6,"layer":0}]
        }));
        assert_eq!(output["failed_nets"], json!(["fail"]));
        assert_eq!(output["nets"][0]["name"], "pass");
        assert_eq!(output["metrics"]["total_wirelength_um"], 6.0);
    }

    #[test]
    fn validates_shapes_references_and_grid_constraints() {
        let valid = json!({
            "mode":"analog_aware","grid_width":7,"grid_height":7,"pitch_um":0.2,
            "nets":[{"name":"a","pins":[pin(1,2,0),pin(2,2,0)]}]
        });
        for (key, value) in [("unexpected", json!(true)), ("mode", json!("other"))] {
            let mut invalid = valid.clone();
            invalid[key] = value;
            assert!(serde_json::from_value::<RouteArgs>(invalid).is_err());
        }
        for (key, value) in [
            ("grid_width", json!(201)),
            ("width_um", json!(0.2)),
            ("min_metal_width_um", json!(0.0)),
            ("power_rail_width_um", json!(0.3)),
            ("min_metal_spacing_um", json!(-0.01)),
            ("via_cost", json!(0.5)),
            ("symmetry_axis_x", json!(2.1)),
            ("symmetry_pairs", json!([["a", "missing"]])),
            ("net_weights", json!({"missing": 2.0})),
            (
                "obstacles",
                json!([{"x1":1,"x2":1,"y1":2,"y2":2,"layer":0}]),
            ),
            ("nets", json!([{"name":"a","pins":[pin(1,2,0),pin(1,2,0)]}])),
            ("nets", json!([{"name":"a","pins":[pin(1,2,0),pin(2,2,8)]}])),
            (
                "nets",
                json!([{"name":"a","pins":[pin(1,2,0),pin(2,2,0)]},
                           {"name":"b","pins":[pin(1,2,0),pin(3,2,0)]}]),
            ),
        ] {
            let mut invalid = valid.clone();
            invalid[key] = value;
            assert!(
                route(serde_json::from_value(invalid).unwrap()).is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn checks_spacing_with_effective_rail_width_and_accepts_equality() {
        let args = json!({
            "mode":"standard_astar","grid_width":6,"grid_height":6,"pitch_um":1.0,
            "nets":[{"name":"VDD!","pins":[pin(0,1,0),pin(4,1,0)]},
                    {"name":"signal","pins":[pin(0,2,0),pin(4,2,0)]}],
            "width_um":0.1,"min_metal_width_um":0.2,"power_rail_width_um":0.4,
            "min_metal_spacing_um":0.7,"emit_skill":true
        });
        let output = run(args.clone());
        assert_eq!(output["ok"], true);
        assert_eq!(output["nets"][0]["width_um"], 0.4);
        assert_eq!(output["nets"][1]["width_um"], 0.2);
        assert_eq!(output["drc_spacing_violations"], json!([]));
        let skill = output["skill_preview"].as_str().unwrap();
        assert!(skill.contains("dbCreateRect"));
        assert!(skill.contains("0.800000000000"));
        assert!(skill.contains("1.200000000000"));

        let mut invalid = args;
        invalid["min_metal_spacing_um"] = json!(0.71);
        let output = run(invalid.clone());
        assert_eq!(output["ok"], false);
        assert_eq!(output["failed_nets"], json!([]));
        assert!(output.get("skill_preview").is_none());
        let violations = output["drc_spacing_violations"].as_array().unwrap();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0]["layer"], 0);
        assert_eq!(violations[0]["nets"], json!(["VDD!", "signal"]));
        assert_eq!(violations[0]["segment_indices"], json!([0, 0]));
        assert!((violations[0]["clearance_um"].as_f64().unwrap() - 0.7).abs() < 1e-12);
        assert_eq!(run(invalid), output);
    }

    #[test]
    fn spacing_uses_corner_distance_and_ignores_other_layers() {
        let mut args = json!({
            "mode":"standard_astar","grid_width":6,"grid_height":6,"pitch_um":1.0,
            "nets":[{"name":"a","pins":[pin(0,1,0),pin(2,1,0)]},
                    {"name":"b","pins":[pin(3,2,0),pin(4,2,0)]}],
            "width_um":0.2,"min_metal_spacing_um":1.0
        });
        assert_eq!(run(args.clone())["ok"], true);
        args["min_metal_spacing_um"] = json!(1.2);
        let output = run(args.clone());
        assert_eq!(output["ok"], false);
        let clearance = output["drc_spacing_violations"][0]["clearance_um"]
            .as_f64()
            .unwrap();
        assert!((clearance - 0.8 * 2.0_f64.sqrt()).abs() < 1e-12);
        args["nets"][1]["pins"] = json!([pin(3, 2, 1), pin(4, 2, 1)]);
        let separated = run(args);
        assert_eq!(separated["ok"], true);
        assert_eq!(separated["drc_spacing_violations"], json!([]));
    }

    fn smic55_fixture() -> Value {
        json!({
            "mode":"standard_astar","grid_width":13,"grid_height":13,"pitch_um":0.5,
            "origin_x_um":-3.0,"origin_y_um":-3.0,"emit_skill":true,
            "nets":[{"name":"in"},{"name":"vdd"},{"name":"vss"}],
            "smic55":{
                "terminals":[
                    {"net":"in","instance":"P1","terminal":"G","shapes":[
                        {"layer":"GT","bbox_um":[-0.42,-0.12,0.74,-0.03]},
                        {"layer":"GT","bbox_um":[-0.42,1.32,0.74,1.41]}
                    ]},
                    {"net":"vdd","instance":"P1","terminal":"B","shapes":[
                        {"layer":"NW","bbox_um":[-0.75,-0.2,0.99,1.5]}
                    ]}
                ],
                "ports":[
                    {"net":"in","pin":pin(0,6,1),"direction":"input"},
                    {"net":"vdd","pin":pin(6,11,1),"direction":"input_output"},
                    {"net":"vss","pin":pin(6,0,1),"direction":"input_output"}
                ],
                "taps":[
                    {"net":"vdd","at_um":[0.5,1.8],"nwell_bbox_um":[-0.75,-0.2,0.99,2.2]},
                    {"net":"vss","at_um":[-0.5,-1.63]}
                ]
            }
        })
    }

    #[test]
    fn emits_smic55_vias_at_off_grid_gate_and_tap_positions_with_oa_ports() {
        let result = run(smic55_fixture());
        assert_eq!(result["ok"], true);
        assert_eq!(result["routed_count"], 3);
        assert_eq!(
            result["nets"][0]["pin_access_vias"][0],
            json!({"definition":"M1_GT","at_um":[0.16,-0.075]})
        );
        assert_eq!(
            result["nets"][1]["pin_access_vias"][0]["definition"],
            "M1_NW"
        );
        assert_eq!(
            result["nets"][2]["pin_access_vias"][0]["definition"],
            "M1_SUB"
        );
        assert!(result["metrics"]["total_vias"].as_u64().unwrap() >= 6);
        assert!(result["nets"][0]["segments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["x1_um"] == 0.16 && s["y1_um"] == -0.075));
        let skill = result["skill_preview"].as_str().unwrap();
        assert!(skill.contains("dbCreateInstTerm"));
        assert!(skill.contains("dbCreateVia"));
        assert!(skill.contains("dbCreatePin"));
        assert!(skill.contains("dbCreateLabel"));
        assert!(skill.contains(r#"icAgentSmic55Via(cv tf "M1_GT" list(0.160000 -0.075000))"#));
    }

    #[test]
    fn smic110_emits_calibre_port_labels_and_uses_the_bound_technology() {
        let mut args = smic55_fixture();
        let fields = args.as_object_mut().unwrap();
        let physical = fields.remove("smic55").unwrap();
        fields.insert("smic110".into(), physical);

        let output = run(args);
        assert_eq!(output["ok"], true);
        let skill = output["skill_preview"].as_str().unwrap();
        assert!(skill.contains(r#"tf~>libName=="smic11mmrf_1233""#));
        assert!(skill.contains(r#"dbCreateLabel(cv list("M2TXT" "drawing")"#));
        assert!(skill.contains(r#"dbCreateRect(cv list(layer "drawing")"#));
    }

    #[test]
    fn physical_guardrails_size_rail_access_and_emit_widened_ports() {
        let mut args = smic55_fixture();
        args["min_metal_width_um"] = json!(0.20);
        args["power_rail_width_um"] = json!(0.24);
        args["min_metal_spacing_um"] = json!(0.08);
        let output = run(args);
        assert_eq!(output["ok"], true, "{output}");
        assert_eq!(output["nets"][0]["width_um"], 0.20);
        assert_eq!(output["nets"][1]["width_um"], 0.24);
        assert_eq!(output["nets"][2]["width_um"], 0.24);
        let skill = output["skill_preview"].as_str().unwrap();
        assert!(skill.contains("list(list(-0.120000 2.380000) list(0.120000 2.620000))"));
    }

    #[test]
    fn routes_named_m1_terminal_with_its_original_oa_name() {
        let mut args = smic55_fixture();
        args["smic55"]["terminals"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "net": "in", "instance": "U2", "terminal": "PLUS",
                "shapes": [{"layer": "M1", "bbox_um": [1.95, 0.9, 2.05, 1.1]}]
            }));
        let result = run(args);
        assert_eq!(result["ok"], true);
        let skill = result["skill_preview"].as_str().unwrap();
        assert!(skill.contains(r#"dbFindAnyInstByName(cv "U2")"#));
        assert!(skill.contains(r#"dbFindTermByName(inst~>master "PLUS")"#));
        assert!(result["nets"][0]["pin_access_vias"]
            .as_array()
            .unwrap()
            .iter()
            .any(|via| via["definition"] == "M2_M1" && via["at_um"][0] == 2.0));
    }

    #[test]
    fn physical_route_checks_edges_between_grid_points_against_foreign_pin_metal() {
        let mut args = smic55_fixture();
        args["nets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name":"cross","pins":[pin(1,6,0),pin(11,6,0)]}));
        args["smic55"]["terminals"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "net":"vdd","instance":"P1","terminal":"D","shapes":[
                    {"layer":"M1","bbox_um":[0.225,-0.25,0.275,0.25]}
                ]
            }));
        let result = run(args);
        assert_eq!(result["ok"], true);
        for s in result["nets"][3]["segments"].as_array().unwrap() {
            if s["layer"] == 0 {
                let coord = |k: &str| s[k].as_f64().unwrap();
                assert!(!Rect::wire(
                    [coord("x1_um"), coord("y1_um")],
                    [coord("x2_um"), coord("y2_um")],
                    0.09
                )
                .touches(Rect([0.225, -0.25, 0.275, 0.25]), METAL_CLEARANCE));
            }
        }
    }

    #[test]
    fn smic55_does_not_emit_partial_skill_when_a_physical_net_fails() {
        let mut args = smic55_fixture();
        args["obstacles"] = json!([
            {"x1":1,"x2":1,"y1":0,"y2":12,"layer":0},
            {"x1":1,"x2":1,"y1":0,"y2":12,"layer":1}
        ]);
        let result = run(args);
        assert_eq!(result["failed_nets"], json!(["in"]));
        assert!(result.get("skill_preview").is_none());
    }

    #[test]
    fn analog_aware_reduces_coupling_vias_symmetry_mismatch_and_parasitic_score() {
        let mut args = json!({
            "mode": "standard_astar", "grid_width": 13, "grid_height": 19, "pitch_um": 0.26,
            "nets": [
                {"name":"vinp","pins":[pin(2,1,0),pin(2,9,0)],"sensitive":true},
                {"name":"vinn","pins":[pin(10,1,0),pin(10,9,0)],"sensitive":true},
                {"name":"bias","pins":[pin(9,2,0),pin(9,8,0)]},
                {"name":"out","pins":[pin(1,15,0),pin(11,15,0)]}
            ],
            "obstacles":[
                {"x1":2,"x2":2,"y1":3,"y2":7,"layer":0},
                {"x1":6,"x2":6,"y1":14,"y2":16,"layer":0}
            ],
            "symmetry_pairs":[["vinp","vinn"]],
            "net_weights":{"bias":3.0,"vinp":2.0,"vinn":2.0,"out":1.0},
            "layer_weights":[0.0,0.25]
        });
        let standard = run(args.clone());
        args["mode"] = json!("analog_aware");
        let analog = run(args.clone());
        for output in [&standard, &analog] {
            assert_eq!(output["ok"], true);
            assert_eq!(output["routed_count"], 4);
        }
        for metric in [
            "crosstalk_adjacencies",
            "total_vias",
            "symmetry_mismatch_um",
            "parasitic_cost_score",
        ] {
            let standard = standard["metrics"][metric].as_f64().unwrap();
            let analog = analog["metrics"][metric].as_f64().unwrap();
            assert!(analog < standard, "{metric}: {standard} -> {analog}");
        }
        assert_eq!(run(args), analog);
    }
}
