use crate::workspace_tools::Workspace;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::sync::OnceLock;

const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;
const MAX_DEVICES: usize = 512;
const LAYERS: usize = 3;
const FEATURES: usize = 8;
const PORTS: usize = 4;
const PAIR_INPUTS: usize = 3 * FEATURES + 10;
const RISK_INPUTS: usize = 2 * FEATURES;
const HIDDEN: usize = 16;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AnalyzeArgs {
    netlist_path: Option<String>,
    netlist_text: Option<String>,
    subckt: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Polarity {
    N,
    P,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
enum Port {
    Drain,
    Gate,
    Source,
    Bulk,
}

impl Port {
    const ALL: [Self; PORTS] = [Self::Drain, Self::Gate, Self::Source, Self::Bulk];
}

pub(crate) struct Device {
    pub(crate) name: String,
    pub(crate) model: String,
    pub(crate) polarity: Polarity,
    model_polarity: Polarity,
    pins: [usize; PORTS],
    pub(crate) width: Option<f64>,
    pub(crate) finger_width: Option<f64>,
    pub(crate) length: Option<f64>,
    pub(crate) fingers: Option<f64>,
    pub(crate) multiplicity: Option<f64>,
    pub(crate) invalid_dimensions: bool,
}

impl Device {
    fn net(&self, port: Port) -> usize {
        self.pins[port as usize]
    }

    fn diode_connected(&self) -> bool {
        self.net(Port::Drain) == self.net(Port::Gate)
    }
}

#[derive(Default)]
struct Net {
    name: String,
    edges: Vec<(usize, Port)>,
    degrees: [usize; PORTS],
}

impl Net {
    fn structural_rail(&self) -> bool {
        let [drain, gate, _, bulk] = self.degrees;
        bulk > 0 && drain == 0 && gate == 0
    }

    fn rail(&self) -> bool {
        named_rail(&self.name)
            || (self.degrees[Port::Bulk as usize] > 0
                && self.degrees[Port::Source as usize] > 0
                && self.degrees[Port::Drain as usize] == 0
                && self.degrees[Port::Gate as usize] == 0)
    }
}

pub(crate) fn named_rail(name: &str) -> bool {
    matches!(
        name.trim_end_matches('!').to_ascii_lowercase().as_str(),
        "0" | "gnd"
            | "ground"
            | "vss"
            | "vdd"
            | "vcc"
            | "vee"
            | "vdda"
            | "vssa"
            | "avdd"
            | "avss"
            | "dvdd"
            | "dvss"
            | "agnd"
            | "dgnd"
    )
}

#[derive(Default)]
pub(crate) struct Graph {
    pub(crate) devices: Vec<Device>,
    nets: Vec<Net>,
}

impl Graph {
    pub(crate) fn is_nmos_bias(&self, device: &Device) -> bool {
        let source = device.net(Port::Source);
        let drain = device.net(Port::Drain);
        device.polarity == Polarity::N
            && (device.diode_connected()
                || (drain != source
                    && self.nets[source].rail()
                    && self.nets[drain].edges.iter().any(|&(index, port)| {
                        port == Port::Source && self.devices[index].polarity == Polarity::N
                    })))
    }
}

enum Scope {
    TopLevel,
    Subcircuit(String),
}

fn polarity(model: &str) -> Polarity {
    if model.starts_with("nmos") || model.starts_with("n12") || model.starts_with("nfet") {
        Polarity::N
    } else if model.starts_with("pmos") || model.starts_with("p12") || model.starts_with("pfet") {
        Polarity::P
    } else {
        Polarity::Unknown
    }
}

fn dimension(value: &str) -> Option<f64> {
    let value = value.to_ascii_lowercase();
    let (number, scale) = [
        ("meg", 1e6),
        ("mil", 25.4e-6),
        ("t", 1e12),
        ("g", 1e9),
        ("k", 1e3),
        ("m", 1e-3),
        ("u", 1e-6),
        ("n", 1e-9),
        ("p", 1e-12),
        ("f", 1e-15),
    ]
    .into_iter()
    .find_map(|(suffix, scale)| value.strip_suffix(suffix).map(|number| (number, scale)))
    .unwrap_or((&value, 1.0));
    let result = number.parse::<f64>().ok()? * scale;
    (result.is_finite() && result > 0.0).then_some(result)
}

fn parameter(
    tokens: &[&str],
    names: &[&str],
    defaults: &BTreeMap<String, Option<f64>>,
    invalid: &mut bool,
) -> Option<f64> {
    let index = tokens.windows(2).position(|pair| {
        pair[1] == "=" && names.iter().any(|name| pair[0].eq_ignore_ascii_case(name))
    })?;
    let value = tokens.get(index + 2).and_then(|token| {
        dimension(token).or_else(|| {
            let name = token.strip_prefix('{')?.strip_suffix('}')?;
            defaults.get(&name.to_ascii_lowercase()).copied().flatten()
        })
    });
    *invalid |= value.is_none();
    value
}

fn statements(text: &str) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut continued = false;
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with(['*', ';', '$']) {
            continue;
        }
        let leading = line.strip_prefix('+');
        let body = leading
            .unwrap_or(line)
            .split([';', '$'])
            .next()
            .unwrap_or("")
            .trim_end();
        let prefix = body.strip_suffix('\\');
        let fragment = prefix.unwrap_or(body);
        if let Some(previous) = rows.last_mut().filter(|_| continued || leading.is_some()) {
            previous.push(' ');
            previous.push_str(fragment);
        } else {
            rows.push(fragment.to_owned());
        }
        continued = prefix.is_some();
    }
    rows
}

fn ade_cell(path: &str) -> Option<String> {
    let path = Path::new(path);
    if path.file_name()?.to_str()? != "input.scs" {
        return None;
    }
    let (cell, run) = path.parent()?.file_name()?.to_str()?.rsplit_once('.')?;
    (!cell.is_empty() && !run.is_empty()).then(|| cell.replace('-', "_"))
}

fn parse(
    text: &str,
    requested: Option<&str>,
    path: Option<&str>,
) -> Result<(Graph, Scope), String> {
    if text.len() > MAX_INPUT_BYTES {
        return Err("Netlist exceeds the 2 MiB limit.".into());
    }
    let rows = statements(text);
    let mut models = BTreeMap::new();
    let mut parameters = BTreeMap::<_, BTreeMap<_, _>>::new();
    let mut scopes = BTreeMap::<String, Vec<&str>>::new();
    let mut top = Vec::new();
    let mut scope = None;
    for row in &rows {
        let mut tokens = row.split_ascii_whitespace();
        let keyword = tokens.next().unwrap_or("").to_ascii_lowercase();
        match keyword.as_str() {
            ".subckt" | "subckt" => {
                let name = tokens.next().ok_or("Subcircuit declaration has no name.")?;
                if scope.is_some() {
                    return Err("Nested subcircuit definitions are unsupported.".into());
                }
                let key = name.to_ascii_lowercase();
                if scopes.insert(key.clone(), Vec::new()).is_some() {
                    return Err(format!("Duplicate subcircuit definition: {name}."));
                }
                scope = Some(key);
            }
            ".ends" | "ends" => scope = None,
            ".param" => {
                let normalized = row.replace('=', " = ");
                let tokens: Vec<_> = normalized.split_ascii_whitespace().skip(1).collect();
                let defaults = parameters.entry(scope.clone()).or_default();
                for assignment in tokens.windows(3).filter(|tokens| tokens[1] == "=") {
                    defaults.insert(assignment[0].to_ascii_lowercase(), dimension(assignment[2]));
                }
            }
            ".model" | "model" => {
                if let Some((name, kind)) = tokens.next().zip(tokens.next()) {
                    let kind = kind.split('(').next().unwrap_or("").to_ascii_lowercase();
                    models.insert((scope.clone(), name.to_ascii_lowercase()), polarity(&kind));
                }
            }
            _ if keyword.starts_with('m')
                || keyword.starts_with("nm")
                || keyword.starts_with("pm") =>
            {
                if let Some(name) = &scope {
                    scopes.get_mut(name).unwrap().push(row);
                } else {
                    top.push(row.as_str());
                }
            }
            _ => {}
        }
    }
    if scope.is_some() {
        return Err("Unterminated subcircuit definition.".into());
    }

    let (rows, scope) = match requested {
        Some(name) if name.trim().is_empty() => return Err("subckt must be nonblank.".into()),
        Some(name) => {
            let key = name.to_ascii_lowercase();
            if let Some(rows) = scopes.get(&key) {
                (rows, Scope::Subcircuit(key))
            } else if scopes.is_empty()
                && path
                    .and_then(ade_cell)
                    .is_some_and(|cell| cell.eq_ignore_ascii_case(name))
                && rows
                    .iter()
                    .any(|row| row.eq_ignore_ascii_case("simulator lang=spectre"))
            {
                (&top, Scope::TopLevel)
            } else {
                return Err(format!("Subcircuit {name} was not found."));
            }
        }
        None if !top.is_empty() || scopes.is_empty() => (&top, Scope::TopLevel),
        None if scopes.len() == 1 => {
            let (name, rows) = scopes.first_key_value().unwrap();
            (rows, Scope::Subcircuit(name.clone()))
        }
        None => {
            return Err("Select a subckt when the netlist defines multiple subcircuits.".into());
        }
    };
    if rows.len() > MAX_DEVICES {
        return Err(format!("The selected scope exceeds {MAX_DEVICES} MOSFETs."));
    }
    let model_scope = match &scope {
        Scope::TopLevel => None,
        Scope::Subcircuit(name) => Some(name.clone()),
    };
    let mut defaults = parameters.remove(&None).unwrap_or_default();
    if let Some(local) = parameters.remove(&model_scope) {
        defaults.extend(local);
    }
    let mut graph = Graph::default();
    let mut net_indices = BTreeMap::new();
    let mut names = BTreeSet::new();
    for row in rows {
        let normalized = row.replace(['(', ')'], " ").replace('=', " = ");
        let tokens: Vec<_> = normalized.split_ascii_whitespace().collect();
        let [name, drain, gate, source, bulk, model, rest @ ..] = tokens.as_slice() else {
            return Err(format!("Malformed four-terminal MOSFET statement: {row}"));
        };
        let lower_name = name.to_ascii_lowercase();
        if !names.insert(lower_name.clone()) {
            return Err(format!("Duplicate MOSFET instance: {name}."));
        }
        let model_key = model.to_ascii_lowercase();
        let model_polarity = models
            .get(&(model_scope.clone(), model_key.clone()))
            .or_else(|| models.get(&(None, model_key.clone())))
            .copied()
            .unwrap_or_else(|| polarity(&model_key));
        let kind = if model_polarity == Polarity::Unknown {
            if lower_name.starts_with("mn") || lower_name.starts_with("nm") {
                Polarity::N
            } else if lower_name.starts_with("mp") || lower_name.starts_with("pm") {
                Polarity::P
            } else {
                Polarity::Unknown
            }
        } else {
            model_polarity
        };
        let device_id = graph.devices.len();
        let pins = [drain, gate, source, bulk].map(|name| {
            *net_indices
                .entry(name.to_ascii_lowercase())
                .or_insert_with(|| {
                    let index = graph.nets.len();
                    graph.nets.push(Net {
                        name: (*name).to_owned(),
                        ..Net::default()
                    });
                    index
                })
        });
        for port in Port::ALL {
            let net = &mut graph.nets[pins[port as usize]];
            net.edges.push((device_id, port));
            net.degrees[port as usize] += 1;
        }
        let mut invalid_dimensions = false;
        graph.devices.push(Device {
            name: (*name).to_owned(),
            model: (*model).to_owned(),
            polarity: kind,
            model_polarity,
            pins,
            width: parameter(rest, &["w"], &defaults, &mut invalid_dimensions),
            finger_width: parameter(rest, &["fw"], &defaults, &mut invalid_dimensions),
            length: parameter(rest, &["l"], &defaults, &mut invalid_dimensions),
            fingers: parameter(rest, &["nf", "fingers"], &defaults, &mut invalid_dimensions),
            multiplicity: parameter(rest, &["m"], &defaults, &mut invalid_dimensions),
            invalid_dimensions,
        });
    }
    if graph.devices.is_empty() {
        return Err("No four-terminal MOSFETs found in the selected scope.".into());
    }
    Ok((graph, scope))
}

type Embedding = [f64; FEATURES];
type Neighbors = [[f64; FEATURES]; PORTS];

fn normalize(mut feature: Embedding) -> Embedding {
    let norm = cosine(feature, feature).sqrt();
    if norm > 0.0 {
        feature.iter_mut().for_each(|value| *value /= norm);
    }
    feature
}

fn cosine(first: Embedding, second: Embedding) -> f64 {
    first.into_iter().zip(second).map(|(a, b)| a * b).sum()
}

#[derive(Deserialize)]
struct Projection {
    // Self channel followed by the four terminal channels in D/G/S/B order.
    weights: [[[f64; FEATURES]; FEATURES]; PORTS + 1],
    bias: Embedding,
}

impl Projection {
    fn apply(&self, previous: Embedding, means: Neighbors) -> Embedding {
        let mut result = self.bias;
        for (inputs, weights) in std::iter::once(previous).chain(means).zip(&self.weights) {
            for (input, row) in inputs.into_iter().zip(weights) {
                for (output, weight) in result.iter_mut().zip(row) {
                    *output += input * weight;
                }
            }
        }
        normalize(result.map(f64::tanh))
    }
}

#[derive(Deserialize)]
struct Layer {
    device: Projection,
    net: Projection,
}

#[derive(Deserialize)]
struct Head {
    hidden_weights: Vec<[f64; HIDDEN]>,
    hidden_bias: [f64; HIDDEN],
    output_weights: [f64; HIDDEN],
    output_bias: [f64; 1],
}

impl Head {
    fn probability<const INPUTS: usize>(&self, inputs: [f64; INPUTS]) -> f64 {
        let mut hidden = self.hidden_bias;
        for (input, row) in inputs.into_iter().zip(&self.hidden_weights) {
            for (output, weight) in hidden.iter_mut().zip(row) {
                *output += input * weight;
            }
        }
        let logit = self.output_bias[0]
            + hidden
                .into_iter()
                .zip(self.output_weights)
                .map(|(input, weight)| input.tanh() * weight)
                .sum::<f64>();
        1.0 / (1.0 + (-logit).exp())
    }
}

#[derive(Deserialize)]
struct Weights {
    layers: [Layer; LAYERS],
    pair: Head,
    risk: Head,
    pair_threshold: f64,
    risk_threshold: f64,
}

fn weights() -> &'static Weights {
    static WEIGHTS: OnceLock<Weights> = OnceLock::new();
    WEIGHTS.get_or_init(|| {
        let weights: Weights = serde_json::from_str(include_str!("../configs/gnn_weights.json"))
            .expect("embedded GNN weights must match the inference architecture");
        assert_eq!(weights.pair.hidden_weights.len(), PAIR_INPUTS);
        assert_eq!(weights.risk.hidden_weights.len(), RISK_INPUTS);
        weights
    })
}

fn net_features(net: &Net) -> Embedding {
    let [d, g, s, b] = net.degrees.map(|degree| (degree as f64).ln_1p());
    normalize([0.0, 1.0, d, g, s, b, f64::from(net.structural_rail()), 0.0])
}

fn embed(graph: &Graph) -> (Vec<Embedding>, Vec<Embedding>) {
    let log_microns = |value: Option<f64>| {
        value.map_or(0.0, |meters| (meters.log10() + 6.0).clamp(-4.0, 4.0) * 0.25)
    };
    let mut devices: Vec<_> = graph
        .devices
        .iter()
        .map(|device| {
            normalize([
                1.0,
                0.0,
                f64::from(device.model_polarity == Polarity::N),
                f64::from(device.model_polarity == Polarity::P),
                log_microns(device.width),
                log_microns(device.length),
                f64::from(device.diode_connected()) * 0.35,
                f64::from(graph.nets[device.net(Port::Source)].structural_rail()) * 0.35,
            ])
        })
        .collect();
    let mut nets: Vec<_> = graph.nets.iter().map(net_features).collect();

    for layer in &weights().layers {
        let next_devices = graph
            .devices
            .iter()
            .zip(&devices)
            .map(|(device, &current)| {
                layer
                    .device
                    .apply(current, device.pins.map(|index| nets[index]))
            })
            .collect();
        let next_nets = graph
            .nets
            .iter()
            .zip(&nets)
            .map(|(net, &current)| {
                let mut sums = [[0.0; FEATURES]; PORTS];
                for &(device, port) in &net.edges {
                    let index = port as usize;
                    for (sum, value) in sums[index].iter_mut().zip(devices[device]) {
                        *sum += value / net.degrees[index] as f64;
                    }
                }
                layer.net.apply(current, sums)
            })
            .collect();
        (devices, nets) = (next_devices, next_nets);
    }
    (devices, nets)
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    DifferentialPair,
    CurrentMirror,
    MatchedPair,
}

fn compatible(first: &Device, second: &Device) -> bool {
    let close = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() <= 0.05 * a.max(b),
        (None, None) => true,
        _ => false,
    };
    first.model.eq_ignore_ascii_case(&second.model)
        && first.pins != second.pins
        && close(first.width, second.width)
        && close(first.finger_width, second.finger_width)
        && close(first.length, second.length)
        && close(first.fingers.or(Some(1.0)), second.fingers.or(Some(1.0)))
        && close(
            first.multiplicity.or(Some(1.0)),
            second.multiplicity.or(Some(1.0)),
        )
}

fn cross_coupled(first: &Device, second: &Device) -> bool {
    first.net(Port::Drain) == second.net(Port::Gate)
        && second.net(Port::Drain) == first.net(Port::Gate)
}

fn role(first: &Device, second: &Device, graph: &Graph) -> Role {
    let gate = first.net(Port::Gate);
    let source = first.net(Port::Source);
    let same_gate = gate == second.net(Port::Gate);
    if same_gate && first.diode_connected() != second.diode_connected() {
        Role::CurrentMirror
    } else if !same_gate
        && source == second.net(Port::Source)
        && !graph.nets[source].structural_rail()
        && !first.diode_connected()
        && !second.diode_connected()
        && !cross_coupled(first, second)
    {
        Role::DifferentialPair
    } else {
        Role::MatchedPair
    }
}

fn pair_probability(graph: &Graph, first: usize, second: usize, embeddings: &[Embedding]) -> f64 {
    let (a, b) = (&graph.devices[first], &graph.devices[second]);
    let (left, right) = (embeddings[first], embeddings[second]);
    let mut inputs = [0.0; PAIR_INPUTS];
    for i in 0..FEATURES {
        inputs[i] = 0.5 * (left[i] + right[i]);
        inputs[FEATURES + i] = (left[i] - right[i]).abs();
        inputs[2 * FEATURES + i] = left[i] * right[i];
    }
    let same = Port::ALL.map(|port| f64::from(a.net(port) == b.net(port)));
    let (ad, bd) = (
        f64::from(a.diode_connected()),
        f64::from(b.diode_connected()),
    );
    let rails = |port| {
        f64::from(graph.nets[a.net(port)].structural_rail())
            + f64::from(graph.nets[b.net(port)].structural_rail())
    };
    let equal_drain_degree =
        graph.nets[a.net(Port::Drain)].degrees == graph.nets[b.net(Port::Drain)].degrees;
    let [d, g, s, bulk] = same;
    inputs[3 * FEATURES..].copy_from_slice(&[
        d,
        g,
        s,
        bulk,
        ad + bd,
        ad * bd,
        rails(Port::Source),
        rails(Port::Gate),
        f64::from(cross_coupled(a, b)),
        f64::from(equal_drain_degree),
    ]);
    weights().pair.probability(inputs)
}

#[derive(Serialize)]
struct DevicePair<'a> {
    devices: [&'a str; 2],
    role: Role,
    cosine_similarity: f64,
    match_probability: f64,
    symmetric_nets: Vec<[&'a str; 2]>,
}

fn pair_devices<'a>(
    graph: &'a Graph,
    embeddings: &[Embedding],
) -> (Vec<DevicePair<'a>>, Vec<[&'a str; 2]>) {
    let mut candidates = Vec::new();
    for (index, first) in graph.devices.iter().enumerate() {
        for (other, second) in graph.devices.iter().enumerate().skip(index + 1) {
            if compatible(first, second) {
                let probability = pair_probability(graph, index, other, embeddings);
                if probability >= weights().pair_threshold {
                    candidates.push((probability, index, other));
                }
            }
        }
    }
    candidates.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| (a.1, a.2).cmp(&(b.1, b.2)))
    });
    let mut paired_devices = BTreeSet::new();
    let mut paired_nets = BTreeSet::new();
    let mut pairs = Vec::new();
    let mut route_pairs = Vec::new();
    for (match_probability, first, second) in candidates {
        if paired_devices.contains(&first) || paired_devices.contains(&second) {
            continue;
        }
        paired_devices.extend([first, second]);
        let cosine_similarity = cosine(embeddings[first], embeddings[second]).clamp(-1.0, 1.0);
        let (first, second) = (&graph.devices[first], &graph.devices[second]);
        let role = role(first, second, graph);
        let mut symmetric_nets = Vec::new();
        for port in Port::ALL {
            let [a, b] = [first.net(port), second.net(port)];
            let [left, right] = [&graph.nets[a], &graph.nets[b]];
            // Equivalent terminal incidence excludes a diode-connected mirror reference
            // paired with an output drain, even when their devices are layout-matched.
            if a == b
                || left.structural_rail()
                || right.structural_rail()
                || left.degrees != right.degrees
            {
                continue;
            }
            let names = [left.name.as_str(), right.name.as_str()];
            if !symmetric_nets.contains(&names) && !symmetric_nets.contains(&[names[1], names[0]]) {
                symmetric_nets.push(names);
            }
            if !paired_nets.contains(&a) && !paired_nets.contains(&b) {
                paired_nets.extend([a, b]);
                route_pairs.push(names);
            }
        }
        pairs.push(DevicePair {
            devices: [&first.name, &second.name],
            role,
            cosine_similarity,
            match_probability,
            symmetric_nets,
        });
    }
    (pairs, route_pairs)
}

#[derive(Serialize)]
struct Risk<'a> {
    net: &'a str,
    risk_score: f64,
    sensitive: bool,
    recommended_weight: f64,
    reason: &'static str,
}

fn risks<'a>(graph: &'a Graph, nets: &[Embedding]) -> Vec<Risk<'a>> {
    graph
        .nets
        .iter()
        .zip(nets)
        .map(|(net, &embedding)| {
            let (risk_score, reason) = if net.structural_rail() {
                (0.0, "Supply or body reference rail by terminal incidence")
            } else {
                let mut inputs = [0.0; RISK_INPUTS];
                inputs[..FEATURES].copy_from_slice(&embedding);
                inputs[FEATURES..].copy_from_slice(&net_features(net));
                (
                    weights().risk.probability(inputs),
                    "Learned MOS graph sensitivity",
                )
            };
            Risk {
                net: &net.name,
                risk_score,
                sensitive: risk_score >= weights().risk_threshold,
                recommended_weight: 1.0 + 4.0 * risk_score,
                reason,
            }
        })
        .collect()
}

fn analyze(text: &str, subckt: Option<&str>, path: Option<&str>) -> Result<Value, String> {
    let (graph, scope) = parse(text, subckt, path)?;
    let (devices, nets) = embed(&graph);
    let (device_pairs, symmetry_pairs) = pair_devices(&graph, &devices);
    let risks = risks(&graph, &nets);
    let sensitive_nets: Vec<_> = risks
        .iter()
        .filter(|risk| risk.sensitive)
        .map(|risk| risk.net)
        .collect();
    let net_weights: BTreeMap<_, _> = risks
        .iter()
        .map(|risk| (risk.net, risk.recommended_weight))
        .collect();
    let (scope, resolved_subckt) = match &scope {
        Scope::TopLevel => ("top_level", None),
        Scope::Subcircuit(name) => ("subcircuit", Some(name)),
    };
    Ok(json!({
        "ok": true, "scope": scope, "requested_subckt": subckt, "resolved_subckt": resolved_subckt,
        "device_count": graph.devices.len(), "net_count": graph.nets.len(), "gnn_layers": LAYERS,
        "symmetry_device_pairs": device_pairs, "net_parasitic_risks": risks,
        "router_hints": {
            "symmetry_pairs": symmetry_pairs, "net_weights": net_weights, "sensitive_nets": sensitive_nets,
        },
    }))
}

pub(crate) fn placement_input(
    text: &str,
    subckt: Option<&str>,
    path: Option<&str>,
    detect_pairs: bool,
) -> Result<(Graph, Vec<[String; 2]>), String> {
    let (graph, _) = parse(text, subckt, path)?;
    let pairs = if detect_pairs {
        let (embeddings, _) = embed(&graph);
        pair_devices(&graph, &embeddings)
            .0
            .into_iter()
            .map(|pair| pair.devices.map(str::to_owned))
            .collect()
    } else {
        Vec::new()
    };
    Ok((graph, pairs))
}

pub(crate) fn read_input(
    ssh: Option<&str>,
    project: Option<&str>,
    path: Option<&str>,
    text: Option<String>,
) -> Result<String, String> {
    match (path, text) {
        (None, Some(text)) => Ok(text),
        (Some(path), None) => {
            let parsed = Path::new(path);
            if parsed.is_absolute()
                || parsed.components().any(|part| part == Component::ParentDir)
                || path.trim().is_empty()
            {
                return Err("netlist_path must be relative to the bound project.".into());
            }
            Workspace::new(ssh, project)?.read_text_file(path)
        }
        _ => Err("Provide exactly one of netlist_path or netlist_text.".into()),
    }
}

pub(crate) fn run(
    ssh: Option<&str>,
    project: Option<&str>,
    args: AnalyzeArgs,
) -> Result<Value, String> {
    let path = args.netlist_path.as_deref();
    let text = read_input(ssh, project, path, args.netlist_text)?;
    analyze(&text, args.subckt.as_deref(), path)
}

#[cfg(test)]
pub(crate) const SMIC55_OTA: &str = "
simulator lang=spectre
MN1 (mirror vinp tail 0) n12ll w=8u l=0.5u nf=1 m=1
MN2 (vout vinn tail 0) n12ll w=8u l=0.5u nf=1 m=1
MP1 (mirror mirror vdd vdd) p12ll w=12u l=0.5u nf=1 m=1
MP2 (vout mirror vdd vdd) p12ll w=12u l=0.5u nf=1 m=1
MNTAIL (tail ibias 0 0) n12ll w=8u l=0.5u nf=1 m=1
MNREF (ibias ibias 0 0) n12ll w=8u l=0.5u nf=1 m=1
VDD (vdd 0) vsource dc=1.2
VINP (vinp 0) vsource dc=0.7 mag=0.5
VINN (vinn 0) vsource dc=0.7 mag=0.5 phase=180
IREF (vdd ibias) isource dc=4e-5
CL (vout 0) capacitor c=1e-12
";

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct PythonReference {
        subckt: String,
        original_devices: Vec<String>,
        original_nets: Vec<String>,
        renamed_netlist: String,
        renamed_devices: Vec<String>,
        renamed_nets: Vec<String>,
        device_embeddings: Vec<Embedding>,
        net_embeddings: Vec<Embedding>,
        pair_candidates: Vec<[usize; 2]>,
        pair_probabilities: Vec<f64>,
        net_risks: Vec<f64>,
        chosen_pairs: Vec<[usize; 2]>,
        sensitive_nets: Vec<usize>,
    }

    #[test]
    fn trained_forward_matches_python_and_is_invariant_to_all_instance_and_net_names() {
        let cases: Vec<PythonReference> =
            serde_json::from_str(include_str!("../gnn_training/parity_reference.json")).unwrap();
        assert_eq!(cases.len(), 2);
        let mut max_error = 0.0_f64;
        for reference in cases {
            let source = match reference.subckt.as_str() {
                "basic_opamp" => include_str!("../docs/evidence/smic55_opamp_pex/source.cdl"),
                "miller_ota_2stage" => {
                    include_str!("../docs/evidence/smic55_miller_ota/source.cdl")
                }
                name => panic!("unexpected parity fixture {name}"),
            };
            let mut compare = |actual: &[f64], expected: &[f64]| {
                assert_eq!(actual.len(), expected.len());
                for (a, b) in actual.iter().zip(expected) {
                    let error = (a - b).abs();
                    max_error = max_error.max(error);
                    assert!(error <= 1e-10, "{}: {a} != {b}", reference.subckt);
                }
            };
            for (text, subckt, device_names, net_names) in [
                (
                    source,
                    Some(reference.subckt.as_str()),
                    &reference.original_devices,
                    &reference.original_nets,
                ),
                (
                    reference.renamed_netlist.as_str(),
                    None,
                    &reference.renamed_devices,
                    &reference.renamed_nets,
                ),
            ] {
                let (graph, _) = parse(text, subckt, None).unwrap();
                let names: Vec<_> = graph.devices.iter().map(|d| &d.name).collect();
                let nets: Vec<_> = graph.nets.iter().map(|n| &n.name).collect();
                assert_eq!(names, device_names.iter().collect::<Vec<_>>());
                assert_eq!(nets, net_names.iter().collect::<Vec<_>>());
                let (devices, nets) = embed(&graph);
                assert_eq!(devices.len(), reference.device_embeddings.len());
                assert_eq!(nets.len(), reference.net_embeddings.len());
                for (actual, expected) in devices.iter().zip(&reference.device_embeddings) {
                    compare(actual, expected);
                }
                for (actual, expected) in nets.iter().zip(&reference.net_embeddings) {
                    compare(actual, expected);
                }
                let mut candidates = Vec::new();
                let mut probabilities = Vec::new();
                for (a, first) in graph.devices.iter().enumerate() {
                    for (b, second) in graph.devices.iter().enumerate().skip(a + 1) {
                        if compatible(first, second) {
                            candidates.push([a, b]);
                            probabilities.push(pair_probability(&graph, a, b, &devices));
                        }
                    }
                }
                assert_eq!(candidates, reference.pair_candidates);
                compare(&probabilities, &reference.pair_probabilities);
                let risks = risks(&graph, &nets);
                compare(
                    &risks.iter().map(|risk| risk.risk_score).collect::<Vec<_>>(),
                    &reference.net_risks,
                );
                let selected: Vec<_> = risks
                    .iter()
                    .enumerate()
                    .filter_map(|(i, risk)| risk.sensitive.then_some(i))
                    .collect();
                assert_eq!(selected, reference.sensitive_nets);
                let (pairs, _) = pair_devices(&graph, &devices);
                let mut chosen: Vec<_> = pairs
                    .iter()
                    .map(|p| {
                        p.devices
                            .map(|name| device_names.iter().position(|n| n == name).unwrap())
                    })
                    .collect();
                chosen.sort_unstable();
                assert_eq!(chosen, reference.chosen_pairs);
            }
        }
        eprintln!("maximum Python–Rust absolute forward error: {max_error:.3e}");
    }

    #[test]
    fn ota_identifies_differential_pair_mirror_and_sensitive_nets_after_instance_renaming() {
        let original = analyze(SMIC55_OTA, None, None).unwrap();
        assert_eq!(original["device_count"], 6);
        assert_eq!(original["net_count"], 8);
        assert_eq!(original["gnn_layers"], 3);
        assert_eq!(
            original["router_hints"]["symmetry_pairs"],
            json!([["vinp", "vinn"]])
        );
        let pairs = original["symmetry_device_pairs"].as_array().unwrap();
        assert!(
            pairs
                .iter()
                .any(|pair| pair["devices"] == json!(["MN1", "MN2"])
                    && pair["role"] == "differential_pair"
                    && pair["symmetric_nets"] == json!([["vinp", "vinn"]]))
        );
        assert!(pairs.iter().any(
            |pair| pair["devices"] == json!(["MP1", "MP2"]) && pair["role"] == "current_mirror"
        ));
        for net in ["vout", "vinp", "vinn", "mirror"] {
            assert!(
                original["router_hints"]["sensitive_nets"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(net))
            );
            assert!(
                original["router_hints"]["net_weights"][net]
                    .as_f64()
                    .unwrap()
                    > 1.0
            );
        }
        for risk in original["net_parasitic_risks"].as_array().unwrap() {
            assert!((0.0..=1.0).contains(&risk["risk_score"].as_f64().unwrap()));
            assert!((1.0..=5.0).contains(&risk["recommended_weight"].as_f64().unwrap()));
        }

        let renamed_text = SMIC55_OTA
            .replace("MN1 ", "M71 ")
            .replace("MN2 ", "M72 ")
            .replace("MP1 ", "M73 ")
            .replace("MP2 ", "M74 ")
            .replace("MNTAIL ", "M75 ")
            .replace("MNREF ", "M76 ");
        let renamed = analyze(&renamed_text, None, None).unwrap();
        assert_eq!(renamed["router_hints"], original["router_hints"]);
        let renamed_pairs = renamed["symmetry_device_pairs"].as_array().unwrap();
        for (old, new) in pairs.iter().zip(renamed_pairs) {
            assert_ne!(old["devices"], new["devices"]);
            for key in [
                "role",
                "cosine_similarity",
                "match_probability",
                "symmetric_nets",
            ] {
                assert_eq!(old[key], new[key]);
            }
        }
    }

    #[test]
    fn parses_real_smic110_inverter_and_aliases_without_m_prefix() {
        let real = "
* auCdl SMIC110 cmos_inv
.SUBCKT cmos_inv VDD VIN VOUT VSS
*.PININFO VIN:I VOUT:O VDD:B VSS:B
MNM0 VOUT VIN VSS VSS n12 W=1e-6 L=200n m=1.0
MPM0 VOUT VIN VDD VDD p12 W=1e-6 L=200n m=1.0
.ENDS
";
        let aliases = "
.subckt inv in out vdd gnd
PM0 out in vdd vdd pmos w=560n l=130n
NM0 out in gnd gnd nmos w=560n l=130n
.ends inv
";
        for (text, subckt, input, output, rails) in [
            (real, "CMOS_INV", "VIN", "VOUT", ["VDD", "VSS"]),
            (aliases, "inv", "in", "out", ["vdd", "gnd"]),
        ] {
            let (graph, _) = parse(text, Some(subckt), None).unwrap();
            assert_eq!(graph.devices.len(), 2);
            assert!(graph.devices.iter().any(|d| d.polarity == Polarity::N));
            assert!(graph.devices.iter().any(|d| d.polarity == Polarity::P));
            let output_json = analyze(text, Some(subckt), None).unwrap();
            assert_eq!(output_json["net_count"], 4);
            assert_eq!(output_json["symmetry_device_pairs"], json!([]));
            let sensitive = output_json["router_hints"]["sensitive_nets"]
                .as_array()
                .unwrap();
            assert_eq!(sensitive.len(), 2);
            assert!(sensitive.contains(&json!(input)));
            assert!(sensitive.contains(&json!(output)));
            for rail in rails {
                assert_eq!(output_json["router_hints"]["net_weights"][rail], 1.0);
            }
        }
    }

    #[test]
    fn scopes_and_continuations_resolve_dimensions_and_normalized_embeddings() {
        let text = "
subckt one (Out In c b)
model nfet nmos
Ma (Out In c b) nfet w = 560n \\
 l=130n
ends one
.SUBCKT two out in c b
Mb out in c b n12 w=.56u
+ L=0.13u
.ENDS
";
        assert!(parse(text, None, None).is_err());
        for scope in ["one", "TWO"] {
            let (graph, _) = parse(text, Some(scope), None).unwrap();
            let device = &graph.devices[0];
            assert!((device.width.unwrap() - 560e-9).abs() < 1e-18);
            assert!((device.length.unwrap() - 130e-9).abs() < 1e-18);
            assert!(device.polarity == Polarity::N);
            let (devices, nets) = embed(&graph);
            for node in devices.into_iter().chain(nets) {
                assert!((cosine(node, node) - 1.0).abs() < 1e-12);
            }
        }
        assert!(parse(SMIC55_OTA, Some("basic_opamp"), None).is_err());
        assert!(matches!(
            parse(
                SMIC55_OTA,
                Some("basic_opamp"),
                Some("basic-opamp.g13c8nt4/input.scs")
            ),
            Ok((_, Scope::TopLevel))
        ));
        assert!(
            parse(
                SMIC55_OTA,
                Some("wrong"),
                Some("basic-opamp.g13c8nt4/input.scs")
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_and_ambiguous_netlists() {
        for text in [
            "",
            "M1 d g s",
            "M1 d g s b n12\nm1 x y z b n12",
            ".subckt amp d g s b\nM1 d g s b n12",
        ] {
            assert!(analyze(text, None, None).is_err(), "{text}");
        }
    }
}
