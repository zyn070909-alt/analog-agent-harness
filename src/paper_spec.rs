use crate::workspace_tools::Workspace;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fmt::Write;
use std::path::Path;

const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;
const SUBCKT: &str = "paper_candidate";

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
enum Pdk {
    #[default]
    #[serde(rename = "smic55llrf_121825")]
    Smic55,
    #[serde(rename = "smic11mmrf_1233")]
    Smic110,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Args {
    paper_path: Option<String>,
    paper_text: Option<String>,
    #[serde(default)]
    target_pdk: Pdk,
}

pub(crate) fn tool_schema() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": "parse_paper_spec",
            "description": "Extract explicitly reported analog IC specs and draft a target-PDK CDL for human topology review. Use inline text or a bound local .txt, .md or text-based .pdf file. PDF requires pdftotext.",
            "parameters": {
                "type": "object", "additionalProperties": false,
                "properties": {
                    "paper_path": {"type": "string", "minLength": 1},
                    "paper_text": {"type": "string", "minLength": 1},
                    "target_pdk": {"type": "string", "enum": ["smic55llrf_121825", "smic11mmrf_1233"], "default": "smic55llrf_121825"}
                },
                "oneOf": [{"required": ["paper_path"]}, {"required": ["paper_text"]}]
            }
        }
    })
}

fn read_paper(ssh: Option<&str>, project: Option<&str>, args: &Args) -> Result<String, String> {
    match (&args.paper_path, &args.paper_text) {
        (None, Some(text)) if text.len() <= MAX_TEXT_BYTES => Ok(text.clone()),
        (None, Some(_)) => Err("Paper text exceeds the 2 MiB limit.".into()),
        (Some(path), None) if !Path::new(path).is_absolute() => {
            let workspace = Workspace::new(ssh, project)?;
            match Path::new(path)
                .extension()
                .and_then(|ext| ext.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref()
            {
                Some("txt" | "md") => workspace.read_text_file(path),
                Some("pdf") => workspace.read_pdf_text(path),
                _ => Err("paper_path must be a relative .txt, .md or .pdf path.".into()),
            }
        }
        (Some(_), None) => Err("paper_path must be relative to the bound project.".into()),
        _ => Err("Provide exactly one of paper_path or paper_text.".into()),
    }
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Topology {
    TwoStageMillerOta,
    SingleStageOta,
    FoldedCascodeOta,
    CmosInverter,
    Unknown,
}

fn topology(text: &str) -> Topology {
    let normalized = text
        .to_lowercase()
        .replace(|c: char| !c.is_alphanumeric(), " ");
    let words: Vec<_> = normalized.split_whitespace().collect();
    let has = |phrase: &str| {
        let phrase: Vec<_> = phrase.split_whitespace().collect();
        words.windows(phrase.len()).any(|window| window == phrase)
    };
    let ota = words.contains(&"ota")
        || has("operational transconductance amplifier")
        || has("operational amplifier")
        || has("op amp")
        || words.contains(&"opamp");
    let two_stage = has("two stage") || has("2 stage");
    let miller = words.contains(&"miller");
    if two_stage && miller && (ota || words.contains(&"amplifier")) {
        Topology::TwoStageMillerOta
    } else if has("folded cascode") && (ota || words.contains(&"amplifier")) {
        Topology::FoldedCascodeOta
    } else if !two_stage && ota && (has("single stage") || has("one stage") || has("1 stage")) {
        Topology::SingleStageOta
    } else if !ota && has("cmos inverter") {
        Topology::CmosInverter
    } else {
        Topology::Unknown
    }
}

#[derive(Clone, Copy)]
enum Unit {
    Db,
    Frequency,
    Degrees,
    Current,
    Voltage,
    Capacitance,
    Celsius,
    Process,
}

impl Unit {
    fn scale(self, unit: &str) -> Option<f64> {
        match (self, unit) {
            (Self::Db, "db")
            | (Self::Frequency, "hz")
            | (Self::Degrees, "°" | "deg" | "degree" | "degrees")
            | (Self::Current, "a")
            | (Self::Voltage, "v")
            | (Self::Capacitance, "f")
            | (Self::Celsius, "c" | "°c" | "celsius")
            | (Self::Process, "nm") => Some(1.0),
            (Self::Frequency, "khz") | (Self::Process, "um") => Some(1e3),
            (Self::Frequency, "mhz") => Some(1e6),
            (Self::Frequency, "ghz") => Some(1e9),
            (Self::Current, "ma") | (Self::Voltage, "mv") => Some(1e-3),
            (Self::Current, "ua") => Some(1e-6),
            (Self::Current, "na") | (Self::Capacitance, "nf") => Some(1e-9),
            (Self::Capacitance, "pf") => Some(1e-12),
            (Self::Capacitance, "ff") => Some(1e-15),
            _ => None,
        }
    }
}

struct Metric {
    key: &'static str,
    unit: Unit,
    aliases: &'static [&'static str],
    optimizer: Option<(&'static str, &'static str)>,
}

const METRICS: &[Metric] = &[
    Metric {
        key: "min_gain_db",
        unit: Unit::Db,
        aliases: &[
            "open loop dc gain",
            "open loop gain",
            "low frequency gain",
            "dc voltage gain",
            "dc gain",
            "voltage gain",
            "a0",
            "a 0",
            "gain",
        ],
        optimizer: Some(("low_freq_gain_db", ">=")),
    },
    Metric {
        key: "min_ugf_hz",
        unit: Unit::Frequency,
        aliases: &[
            "unity gain bandwidth",
            "unity gain frequency",
            "unity gain",
            "gain bandwidth product",
            "gain bandwidth",
            "ugf",
            "ugbw",
            "ugb",
            "gbwp",
            "gbw",
        ],
        optimizer: Some(("ugf_hz", ">=")),
    },
    Metric {
        key: "min_pm_deg",
        unit: Unit::Degrees,
        aliases: &["phase margin", "pm"],
        optimizer: Some(("phase_margin_deg", ">=")),
    },
    Metric {
        key: "max_idd_a",
        unit: Unit::Current,
        aliases: &[
            "quiescent supply current",
            "quiescent current",
            "dc supply current",
            "dc current consumption",
            "supply current",
            "current consumption",
            "idd",
            "i dd",
            "iq",
        ],
        optimizer: Some(("idd_a", "<=")),
    },
    Metric {
        key: "vdd_v",
        unit: Unit::Voltage,
        aliases: &[
            "power supply voltage",
            "supply voltage",
            "supply",
            "vdd",
            "v dd",
        ],
        optimizer: None,
    },
    Metric {
        key: "load_f",
        unit: Unit::Capacitance,
        aliases: &[
            "output load capacitance",
            "load capacitance",
            "capacitive load",
            "output load",
            "c load",
            "cload",
            "c l",
            "cl",
            "load",
        ],
        optimizer: None,
    },
    Metric {
        key: "temp_c",
        unit: Unit::Celsius,
        aliases: &["operating temperature", "temperature", "temp"],
        optimizer: None,
    },
    Metric {
        key: "source_process_nm",
        unit: Unit::Process,
        aliases: &[
            "process node",
            "cmos process",
            "cmos technology",
            "technology node",
            "technology",
            "process",
        ],
        optimizer: None,
    },
];

// Lex paper numbers separately from adjacent units while keeping exponent signs.
fn lex(line: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let numeric = first.is_ascii_digit()
            || (matches!(first, '+' | '-' | '.')
                && rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit));
        let end = if numeric {
            let bytes = rest.as_bytes();
            let mut end = usize::from(matches!(first, '+' | '-'));
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
            if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
                end += 1;
                while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                    end += 1;
                }
            }
            if matches!(bytes.get(end), Some(b'e' | b'E')) {
                let mut exponent = end + 1;
                if matches!(bytes.get(exponent), Some(b'+' | b'-')) {
                    exponent += 1;
                }
                if bytes.get(exponent).is_some_and(u8::is_ascii_digit) {
                    end = exponent + 1;
                    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                        end += 1;
                    }
                }
            }
            end
        } else if first.is_alphabetic() || first == '°' {
            rest.char_indices()
                .find(|&(_, c)| !c.is_alphabetic() && c != '°')
                .map_or(rest.len(), |(i, _)| i)
        } else {
            first.len_utf8()
        };
        if numeric || first.is_alphabetic() || matches!(first, '°' | '<' | '>' | '≤' | '≥' | '|')
        {
            tokens.push(&rest[..end]);
        }
        rest = &rest[end..];
    }
    tokens
}

fn best_label(tokens: &[&str]) -> Option<(usize, usize)> {
    METRICS
        .iter()
        .enumerate()
        .flat_map(|(index, metric)| metric.aliases.iter().map(move |alias| (index, alias)))
        .filter_map(|(index, alias)| {
            let words = alias.split_whitespace();
            let length = words.clone().count();
            (tokens.len() >= length && tokens[..length].iter().copied().eq(words))
                .then_some((index, length))
        })
        .max_by_key(|&(_, length)| length)
}

fn quantity(metric: &Metric, prefix: &[&str], suffix: &[&str]) -> Option<(f64, bool)> {
    let first_value = suffix.iter().position(|word| word.parse::<f64>().is_ok());
    let forward = first_value.and_then(|i| {
        let before = &suffix[..i];
        let lead = prefix
            .last()
            .copied()
            .filter(|word| matches!(*word, "min" | "minimum" | "max" | "maximum"));
        let bounds: Vec<_> = lead.into_iter().chain(before.iter().copied()).collect();
        let min = bounds
            .iter()
            .any(|word| matches!(*word, "min" | "minimum" | "least" | "above" | ">" | "≥"));
        let max = bounds
            .iter()
            .any(|word| matches!(*word, "max" | "maximum" | "most" | "below" | "<" | "≤"));
        if (min && max)
            || metric
                .optimizer
                .is_some_and(|(_, op)| (min && op == "<=") || (max && op == ">="))
        {
            return None;
        }
        if !before.iter().all(|word| {
            metric.unit.scale(word).is_some()
                || matches!(
                    *word,
                    "|" | "is"
                        | "was"
                        | "of"
                        | "at"
                        | "a"
                        | "the"
                        | "about"
                        | "approximately"
                        | "around"
                        | "achieved"
                        | "reached"
                        | "typically"
                        | "typ"
                        | "measured"
                        | "simulated"
                        | "nominal"
                        | "min"
                        | "minimum"
                        | "max"
                        | "maximum"
                        | "least"
                        | "most"
                        | "above"
                        | "below"
                        | ">"
                        | "≥"
                        | "<"
                        | "≤"
                )
        }) {
            return None;
        }
        let after = &suffix[i + 1..];
        let scale = after
            .iter()
            .copied()
            .find(|word| *word != "|")
            .and_then(|word| metric.unit.scale(word))
            .or_else(|| before.iter().find_map(|word| metric.unit.scale(word)))?;
        // A row with multiple values under the same label needs column context.
        if after
            .iter()
            .take_while(|word| {
                **word == "|" || metric.unit.scale(word).is_some() || word.parse::<f64>().is_ok()
            })
            .any(|word| word.parse::<f64>().is_ok())
        {
            return None;
        }
        Some((suffix[i].parse::<f64>().ok()? * scale, min || max))
    });
    let (value, explicit) = forward.or_else(|| {
        let [.., value, unit] = prefix else {
            return None;
        };
        Some((value.parse::<f64>().ok()? * metric.unit.scale(unit)?, false))
    })?;
    (value.is_finite()
        && match metric.unit {
            Unit::Db | Unit::Celsius => true,
            Unit::Degrees => value.abs() <= 360.0,
            Unit::Capacitance => value >= 0.0,
            _ => value > 0.0,
        })
    .then_some((value, explicit))
}

#[derive(Default)]
struct Candidate {
    selected: Option<(f64, bool)>,
    conflicting: bool,
}

impl Candidate {
    fn record(&mut self, value: f64, explicit: bool) {
        match self.selected {
            None => self.selected = Some((value, explicit)),
            Some((_, false)) if explicit => {
                self.selected = Some((value, explicit));
                self.conflicting = false;
            }
            Some((previous, same_priority)) if same_priority == explicit => {
                self.conflicting |=
                    (previous - value).abs() > previous.abs().max(value.abs()) * 1e-12;
            }
            _ => {}
        }
    }

    fn value(&self) -> Option<f64> {
        self.selected
            .map(|(value, _)| value)
            .filter(|_| !self.conflicting)
    }
}

// Poppler preserves printed column positions with runs of spaces. Markdown
// carries the same structure with pipes.
fn table_cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    if line.contains('|') {
        line.trim_matches('|').split('|').map(str::trim).collect()
    } else {
        line.split("  ")
            .flat_map(|cell| cell.split('\t'))
            .map(str::trim)
            .filter(|cell| !cell.is_empty())
            .collect()
    }
}

fn extract(text: &str) -> [Candidate; METRICS.len()] {
    let mut candidates = std::array::from_fn(|_| Candidate::default());
    let mut work_column = None;
    for line in text.lines() {
        let normalized = line
            .to_lowercase()
            .replace(['µ', 'μ'], "u")
            .replace('−', "-");
        let cells = table_cells(&normalized);
        if cells.len() < 2 {
            work_column = None;
        } else if let Some(column) = cells.iter().position(|cell| {
            matches!(
                cell.trim_matches(['*', '_', ' ']),
                "this work" | "proposed" | "proposed work"
            )
        }) {
            work_column = (column > 0).then_some((column, cells.len()));
            continue;
        }
        let selected = work_column
            .filter(|&(_, count)| count == cells.len())
            .map(|(column, _)| {
                // Retain an explicit unit column as well as units in row labels.
                format!(
                    "{} | {} | {}",
                    cells[0],
                    cells[column],
                    cells
                        .iter()
                        .skip(1)
                        .find(|cell| METRICS
                            .iter()
                            .any(|metric| metric.unit.scale(cell).is_some()))
                        .unwrap_or(&"")
                )
            });
        let tokens = lex(selected.as_deref().unwrap_or(&normalized));
        let mut labels = Vec::new();
        let mut start = 0;
        while start < tokens.len() {
            if let Some((metric, length)) = best_label(&tokens[start..]) {
                labels.push((start, start + length, metric));
                start += length;
            } else {
                start += 1;
            }
        }
        for (i, &(start, end, metric)) in labels.iter().enumerate() {
            let prefix_start = if i == 0 { 0 } else { labels[i - 1].1 };
            let next_start = labels.get(i + 1).map_or(tokens.len(), |label| label.0);
            if let Some((value, explicit)) = quantity(
                &METRICS[metric],
                &tokens[prefix_start..start],
                &tokens[end..next_start],
            ) {
                candidates[metric].record(value, explicit);
            }
        }
    }
    candidates
}

#[derive(Clone, Copy, Serialize)]
struct Parameter {
    name: &'static str,
    min: f64,
    max: f64,
    initial: f64,
    unit: &'static str,
}

impl Parameter {
    const fn width(name: &'static str, initial: f64) -> Self {
        Self {
            name,
            min: 0.5,
            max: 80.0,
            initial,
            unit: "u",
        }
    }
}

const LENGTH: Parameter = Parameter {
    name: "l_mos",
    min: 0.2,
    max: 2.0,
    initial: 0.5,
    unit: "u",
};
const COMP: Parameter = Parameter {
    name: "c_comp",
    min: 0.1,
    max: 10.0,
    initial: 2.0,
    unit: "p",
};

struct Mos {
    name: &'static str,
    terminals: &'static str,
    width: &'static str,
}

const INPUT_PAIR: &[Mos] = &[
    Mos {
        name: "MN1",
        terminals: "mirror vinn tail vss",
        width: "w_in",
    },
    Mos {
        name: "MN2",
        terminals: "stage_out vinp tail vss",
        width: "w_in",
    },
    Mos {
        name: "MNTAIL",
        terminals: "tail vb_n vss vss",
        width: "w_bias",
    },
    Mos {
        name: "MNREF",
        terminals: "vb_n vb_n vss vss",
        width: "w_bias",
    },
    Mos {
        name: "MP1",
        terminals: "mirror mirror vdd vdd",
        width: "w_load",
    },
    Mos {
        name: "MP2",
        terminals: "stage_out mirror vdd vdd",
        width: "w_load",
    },
];
const SECOND_STAGE: &[Mos] = &[
    Mos {
        name: "MP3",
        terminals: "vout stage_out vdd vdd",
        width: "w_second_p",
    },
    Mos {
        name: "MN3",
        terminals: "vout vb_n vss vss",
        width: "w_second_n",
    },
];
const FOLDED: &[Mos] = &[
    Mos {
        name: "MN1",
        terminals: "fold_l vinp tail vss",
        width: "w_in",
    },
    Mos {
        name: "MN2",
        terminals: "fold_r vinn tail vss",
        width: "w_in",
    },
    Mos {
        name: "MNTAIL",
        terminals: "tail vb_n vss vss",
        width: "w_bias",
    },
    Mos {
        name: "MP1",
        terminals: "fold_l vb_p vdd vdd",
        width: "w_src",
    },
    Mos {
        name: "MP2",
        terminals: "fold_r vb_p vdd vdd",
        width: "w_src",
    },
    Mos {
        name: "MP3",
        terminals: "mirror vb_fold fold_l vdd",
        width: "w_fold",
    },
    Mos {
        name: "MP4",
        terminals: "vout vb_fold fold_r vdd",
        width: "w_fold",
    },
    Mos {
        name: "MN3",
        terminals: "sink_l mirror vss vss",
        width: "w_sink",
    },
    Mos {
        name: "MN4",
        terminals: "sink_r mirror vss vss",
        width: "w_sink",
    },
    Mos {
        name: "MN5",
        terminals: "mirror vb_cas sink_l vss",
        width: "w_cas",
    },
    Mos {
        name: "MN6",
        terminals: "vout vb_cas sink_r vss",
        width: "w_cas",
    },
];
const INVERTER: &[Mos] = &[
    Mos {
        name: "MN1",
        terminals: "vout vin vss vss",
        width: "w_n",
    },
    Mos {
        name: "MP1",
        terminals: "vout vin vdd vdd",
        width: "w_p",
    },
];

fn starter(topology: Topology, pdk: Pdk) -> (Option<String>, Vec<Parameter>) {
    let (ports, mos, sizes): (&str, &[Mos], &[_]) = match topology {
        Topology::SingleStageOta | Topology::TwoStageMillerOta => (
            "vinp vinn vout vdd vss vb_n",
            INPUT_PAIR,
            &[("w_in", 20.0), ("w_load", 22.0), ("w_bias", 8.0)],
        ),
        Topology::FoldedCascodeOta => (
            "vinp vinn vout vdd vss vb_n vb_p vb_fold vb_cas",
            FOLDED,
            &[
                ("w_in", 8.0),
                ("w_bias", 8.0),
                ("w_src", 12.0),
                ("w_fold", 12.0),
                ("w_sink", 8.0),
                ("w_cas", 8.0),
            ],
        ),
        Topology::CmosInverter => ("vin vout vdd vss", INVERTER, &[("w_n", 1.0), ("w_p", 2.0)]),
        Topology::Unknown => return (None, Vec::new()),
    };
    let (nmos, pmos) = match pdk {
        Pdk::Smic55 => ("n12ll", "p12ll"),
        Pdk::Smic110 => ("n12", "p12"),
    };
    let mut parameters = vec![LENGTH];
    parameters.extend(
        sizes
            .iter()
            .map(|&(name, initial)| Parameter::width(name, initial)),
    );
    let miller = topology == Topology::TwoStageMillerOta;
    if miller {
        parameters.extend([
            Parameter::width("w_second_p", 63.3),
            Parameter::width("w_second_n", 16.0),
            COMP,
        ]);
    }

    let mut cdl = format!("* Candidate template. Dimensions and compensation are starter seeds.\n.SUBCKT {SUBCKT} {ports}\n");
    for parameter in &parameters {
        writeln!(
            cdl,
            ".PARAM {}={}{}",
            parameter.name, parameter.initial, parameter.unit
        )
        .unwrap();
    }
    for device in mos.iter().chain(SECOND_STAGE.iter().filter(|_| miller)) {
        let model = if device.name.starts_with("MN") {
            nmos
        } else {
            pmos
        };
        let terminals = if topology == Topology::SingleStageOta {
            match device.name {
                "MN1" => "mirror vinp tail vss",
                "MN2" => "vout vinn tail vss",
                "MP2" => "vout mirror vdd vdd",
                _ => device.terminals,
            }
        } else {
            device.terminals
        };
        writeln!(
            cdl,
            "{} {terminals} {model} W={{{}}} L={{l_mos}}",
            device.name, device.width
        )
        .unwrap();
    }
    if miller {
        cdl.push_str("CC stage_out vout {c_comp}\n");
    }
    writeln!(cdl, ".ENDS {SUBCKT}").unwrap();
    (Some(cdl), parameters)
}

pub(crate) fn run(ssh: Option<&str>, project: Option<&str>, args: Args) -> Result<Value, String> {
    let text = read_paper(ssh, project, &args)?;
    if text.trim().is_empty() {
        return Err("No paper text found. Supply readable text or a searchable PDF.".into());
    }

    let text = text
        .lines()
        .take_while(|line| {
            !line
                .trim_matches(|c: char| c.is_whitespace() || c == '#' || c == ':')
                .eq_ignore_ascii_case("references")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let topology = topology(&text);
    let (starter_cdl, parameters) = starter(topology, args.target_pdk);
    let mut missing = vec![
        "Confirm the target PDK device options, allowed supply range, model deck and process corner.",
        "Confirm stimulus and testbench conditions, including the measurement setup and load parasitics.",
        "Review starter dimensions and optimizer bounds against the target PDK.",
        "Confirm whether reported gain, bandwidth, margin and current are acceptance targets for the new design.",
    ].into_iter().map(str::to_owned).collect::<Vec<_>>();
    match topology {
        Topology::TwoStageMillerOta => missing.extend([
            "Confirm input common-mode and reference bias current at vb_n.",
            "Confirm the compensation capacitor, its PDK implementation, and whether a nulling resistor is required.",
        ].map(str::to_owned)),
        Topology::SingleStageOta => missing.push("Confirm input common-mode and reference bias current at vb_n.".into()),
        Topology::FoldedCascodeOta => missing.push("Confirm input common-mode and tail, fold, load and cascode bias voltages and currents.".into()),
        Topology::Unknown => missing.push("Confirm the topology from the paper schematic before generating a CDL.".into()),
        Topology::CmosInverter => {}
    }

    let mut specs = Map::new();
    let mut constraints = Vec::new();
    for (metric, candidate) in METRICS.iter().zip(extract(&text)) {
        if let Some(value) = candidate.value() {
            specs.insert(metric.key.into(), json!(value));
            if let Some((name, op)) = metric.optimizer {
                constraints.push(json!({"metric": name, "op": op, "target": value}));
            }
        } else {
            let reason = if candidate.conflicting {
                "Resolve conflicting reported values for"
            } else {
                "Supply or confirm"
            };
            missing.push(format!("{reason} {}.", metric.key));
        }
    }
    if constraints.is_empty() {
        missing.push(
            "Supply at least one electrical constraint before calling optimize_circuit_params."
                .into(),
        );
    }
    Ok(json!({
        "ok": true,
        "topology_class": topology,
        "target_pdk": args.target_pdk,
        "extracted_specs": specs,
        "missing_assumptions": missing,
        "starter_cdl": starter_cdl,
        "starter_subckt": starter_cdl.as_ref().map(|_| SUBCKT),
        "optimizer_parameters": parameters,
        "optimizer_constraints": constraints,
        "requires_human_netlist_review": true,
    }))
}

#[cfg(test)]
pub(crate) const MILLER_EXCERPT: &str = "
The two-stage operational transconductance amplifier uses Miller compensation
and is fabricated in a 55-nm CMOS process.

| Parameter | Measured |
| --- | --- |
| Open-loop DC gain (dB) | 74.5 |
| Unity-gain bandwidth | 25 MHz |
| Phase margin (°) | 60 |
| Quiescent supply current | 140 µA |
| Supply voltage | 1.2V |
| Load capacitance | 1.5 pF |
| Temperature | −20 °C |
";

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: Value) -> Value {
        run(None, None, serde_json::from_value(input).unwrap()).unwrap()
    }

    #[test]
    fn extracts_miller_table_and_generates_typed_optimizer_inputs() {
        let result = parse(json!({"paper_text": MILLER_EXCERPT}));
        assert_eq!(result["topology_class"], "two_stage_miller_ota");
        assert_eq!(result["target_pdk"], "smic55llrf_121825");
        let expected = [
            ("min_gain_db", 74.5),
            ("min_ugf_hz", 25e6),
            ("min_pm_deg", 60.0),
            ("max_idd_a", 140e-6),
            ("vdd_v", 1.2),
            ("load_f", 1.5e-12),
            ("temp_c", -20.0),
            ("source_process_nm", 55.0),
        ];
        assert_eq!(
            result["extracted_specs"].as_object().unwrap().len(),
            expected.len()
        );
        for (key, expected) in expected {
            let actual = result["extracted_specs"][key].as_f64().unwrap();
            assert!(
                (actual - expected).abs() <= expected.abs() * 1e-12,
                "{key}: {actual}"
            );
        }
        assert_eq!(
            result["optimizer_constraints"][0],
            json!({"metric":"low_freq_gain_db","op":">=","target":74.5})
        );
        assert_eq!(result["optimizer_constraints"][3]["op"], "<=");
        assert!(result["optimizer_parameters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "c_comp" && p["unit"] == "p"));
        assert_eq!(result["requires_human_netlist_review"], true);
        let cdl = result["starter_cdl"].as_str().unwrap();
        assert!(cdl.contains("n12ll W={w_in} L={l_mos}"));
        assert!(cdl.contains("CC stage_out vout {c_comp}"));
    }

    #[test]
    fn parses_prose_and_tracks_ambiguous_or_missing_values() {
        let result = parse(json!({"paper_text": "
A single-stage OTA has a DC gain of 62 dB and a UGF of 2.5e7Hz.
Maximum supply current is 0.2 mA. The measured current consumption is 90 uA.
Gain: 61 dB.
| Phase margin (deg) | 62 | 65 |
Supply voltage is 1.2 V for a 2.5-pF capacitive load.
"}));
        assert_eq!(result["topology_class"], "single_stage_ota");
        let specs = &result["extracted_specs"];
        assert_eq!(specs["min_ugf_hz"], 25e6);
        assert_eq!(specs["max_idd_a"], 0.0002);
        assert_eq!(specs["load_f"].as_f64().unwrap(), 2.5e-12);
        assert!(specs.get("min_pm_deg").is_none());
        assert!(specs.get("source_process_nm").is_none());
        assert!(specs.get("min_gain_db").is_none());
        let missing = result["missing_assumptions"].as_array().unwrap();
        assert!(missing.contains(&json!(
            "Resolve conflicting reported values for min_gain_db."
        )));
        assert!(missing.contains(&json!("Supply or confirm source_process_nm.")));
        let cdl = result["starter_cdl"].as_str().unwrap();
        assert!(cdl.contains("MN2 vout vinn tail vss"));
        assert!(!cdl.contains("c_comp"));
    }

    #[test]
    fn comparative_tables_pick_only_the_papers_own_column() {
        let result = parse(json!({"paper_text": "
A single-stage OTA in 0.11-um CMOS technology.
| Parameter | Unit | Ref. 1 | **This work** | Ref. 2 |
| --- | --- | --- | --- | --- |
| DC gain | dB | 70 | 74 | 65 |
| VDD | V | 1.1 | 1.2 | 1.3 |

Metric                          Ref. 1     Proposed     Ref. 2
Unity-gain bandwidth (MHz)       6.2        14.1         11.2

REFERENCES
A two-stage Miller OTA with a 40 dB gain.
"}));
        assert_eq!(result["topology_class"], "single_stage_ota");
        assert_eq!(
            result["extracted_specs"],
            json!({
                "min_gain_db": 74.0, "min_ugf_hz": 14.1e6, "vdd_v": 1.2, "source_process_nm": 110.0
            })
        );
    }

    #[test]
    fn selects_smic110_and_drafts_distinct_topologies() {
        for (paper, topology, count) in [
            (
                "CMOS inverter in a 0.11-um CMOS process",
                "cmos_inverter",
                2,
            ),
            (
                "A folded-cascode operational amplifier",
                "folded_cascode_ota",
                11,
            ),
        ] {
            let result = parse(json!({"paper_text": paper, "target_pdk": "smic11mmrf_1233"}));
            assert_eq!(result["topology_class"], topology);
            let cdl = result["starter_cdl"].as_str().unwrap();
            assert!(cdl.contains(" n12 W={"));
            assert!(cdl.contains(" p12 W={"));
            let (graph, _) =
                crate::gnn_constraints::placement_input(cdl, None, None, true).unwrap();
            assert_eq!(graph.devices.len(), count);
            assert!(graph
                .devices
                .iter()
                .all(|d| d.width.is_some() && d.length.is_some()));
        }
    }

    #[test]
    fn unknown_topology_does_not_fabricate_circuit_or_targets() {
        let result =
            parse(json!({"paper_text": "A mixer achieves 4 dB conversion gain. Gain below 5 dB."}));
        assert_eq!(result["topology_class"], "unknown");
        assert!(result["starter_cdl"].is_null());
        assert_eq!(result["optimizer_parameters"], json!([]));
        assert_eq!(result["optimizer_constraints"], json!([]));
        assert_eq!(result["extracted_specs"], json!({}));
    }
}
