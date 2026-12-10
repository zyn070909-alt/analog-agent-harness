use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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
            if net.pins.len() < 2 || pin_count > MAX_PINS {
                return Err(format!(
                    "Each net needs two pins, with at most {MAX_PINS} pins overall."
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
        validate_range("pitch_um", args.pitch_um, 0.000001, 10000.0)?;
        let width = args.width_um.unwrap_or(args.pitch_um / 2.0);
        if !(0.0000005..args.pitch_um).contains(&width) {
            return Err("width_um must be at least 0.0000005 and strictly below pitch_um.".into());
        }
        validate_range("origin_x_um", args.origin_x_um, -1e6, 1e6)?;
        validate_range("origin_y_um", args.origin_y_um, -1e6, 1e6)?;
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
                wirelength_um: 0.0,
                vias: 0,
                segments: Vec::new(),
                via_points: Vec::new(),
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
            // Use the same scoring formula for both routing modes.
            parasitic_cost_score +=
                self.costs.net[index] * (parasitic + DEFAULT_VIA_COST * output.vias as f64);
            total_wirelength_um += output.wirelength_um;
            total_vias += output.vias;
            nets.push(output);
        }
        let skill = self.args.emit_skill.then(|| self.skill_preview(&nets));
        let mut result = json!({
            "ok": failed_nets.is_empty(), "mode": self.args.mode, "routed_count": nets.len(), "failed_nets": failed_nets,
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
        let width = self.args.width_um.unwrap_or(self.args.pitch_um / 2.0);
        let mut skill = String::from(
            "; Evaluate this procedure, then call icAgentDrawAnalogRoute(candidateCv)\n\
             ; Metal drawing only. Use the via coordinates with the candidate's PDK via definitions.\n\
             procedure(icAgentDrawAnalogRoute(cv)\n",
        );
        for net in nets {
            for segment in &net.segments {
                let layer = segment.layer + 1;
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
}

#[derive(Serialize)]
struct NetOutput<'a> {
    name: &'a str,
    wirelength_um: f64,
    vias: usize,
    segments: Vec<Segment>,
    via_points: Vec<Via>,
}

#[derive(Serialize)]
struct Segment {
    layer: usize,
    x1_um: f64,
    y1_um: f64,
    x2_um: f64,
    y2_um: f64,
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
                assert!(
                    owners
                        .insert((x, y, layer), index)
                        .is_none_or(|previous| previous == index)
                );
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
