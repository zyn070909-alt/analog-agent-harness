use super::{parse_receipt, Design, Mos, DESIGN};
use crate::bridge::{opamp_host, skill_string as literal, with_opamp_ciw};
use serde_json::{json, Value};
use std::path::Path;

const DRAW: &str = include_str!("draw.il");
const READ: &str = include_str!("read.il");
const NETLIST: &str = include_str!("netlist.sh");
const SIMULATE: &str = include_str!("simulate.sh");

const MOS_PLACEMENT: [(&str, &str, &str); 6] = [
    ("MP1", "'(0.25 3.25)", "MY"),
    ("MP2", "'(3.75 3.25)", "R0"),
    ("MN1", "'(-0.25 1.25)", "R0"),
    ("MN2", "'(4.25 1.25)", "MY"),
    ("MNTAIL", "'(1.75 -1)", "R0"),
    ("MNREF", "'(-2.25 -1)", "R0"),
];

const PORT_PLACEMENT: [(&str, &str, &str); 6] = [
    ("vinp", "'(-1.75 1.25)", "R0"),
    ("vinn", "'(5.75 1.25)", "MY"),
    ("vout", "'(5.75 2.25)", "R0"),
    ("vdd", "'(2 4.5)", "R270"),
    ("vss", "'(0 -2.5)", "R90"),
    ("ibias", "'(-4 -1)", "R0"),
];

fn dimensions(mos: &Mos) -> [(&'static str, String); 5] {
    [
        ("w", format!("{}u", mos.w_um * f64::from(mos.fingers))),
        ("fw", format!("{}u", mos.w_um)),
        ("l", format!("{}u", mos.l_um)),
        ("fingers", mos.fingers.to_string()),
        ("m", mos.m.to_string()),
    ]
}

fn drawing(design: &Design, library: &str, path: &str) -> Result<String, String> {
    let mut devices = Vec::new();
    for (name, point, orientation) in MOS_PLACEMENT {
        let mos = design
            .instances
            .iter()
            .find(|mos| mos.name == name)
            .ok_or_else(|| {
                format!("Missing layout position for {name} in the electrical definition")
            })?;
        let params = dimensions(mos)
            .map(|(key, value)| format!("list({} {})", literal(key), literal(&value)));
        devices.push(format!(
            "list({} {} {point} {} list({}))",
            literal(name),
            literal(&mos.cell),
            literal(orientation),
            params.join(" ")
        ));
    }

    let mut ports = Vec::new();
    for (name, point, orientation) in PORT_PLACEMENT {
        let port = design
            .ports
            .iter()
            .find(|port| port.name == name)
            .ok_or_else(|| format!("Missing port {name} in the electrical definition"))?;
        let master = match port.direction.as_str() {
            "input" => "ipin",
            "output" => "opin",
            "inputOutput" => "iopin",
            other => return Err(format!("Unsupported port direction {other}")),
        };
        ports.push(format!(
            "list({} {} {point} {} {})",
            literal(name),
            literal(&port.direction),
            literal(orientation),
            literal(master)
        ));
    }
    let net = |name: &str, pin: &str| -> Result<String, String> {
        design
            .instances
            .iter()
            .find(|mos| mos.name == name)
            .and_then(|mos| mos.pins.get(pin))
            .map(|net| literal(net))
            .ok_or_else(|| format!("Missing connection for {name}.{pin}"))
    };
    Ok(format!(
        "progn(\n{DRAW}\nahOpampDraw({} {} {} {} list({}) list({}) {} {} {} {}))",
        literal(library),
        literal(path),
        literal(&design.cell),
        literal(&design.pdk_library),
        devices.join(" "),
        ports.join(" "),
        net("MP1", "D")?,
        net("MNTAIL", "D")?,
        net("MN1", "B")?,
        net("MNTAIL", "G")?,
    ))
}

fn quantity(value: &str) -> Option<f64> {
    let (number, scale) = match value.as_bytes().last()? {
        b'u' => (value.strip_suffix('u')?, 1e-6),
        b'n' => (value.strip_suffix('n')?, 1e-9),
        b'p' => (value.strip_suffix('p')?, 1e-12),
        _ => (value, 1.0),
    };
    let numeric = number.parse::<f64>().ok()? * scale;
    numeric.is_finite().then_some(numeric)
}

fn compare(actual: &[Value], design: &Design, library: &str) -> Result<(), String> {
    let [lib, cell, view, ports, devices] = actual else {
        return Err("Incomplete OA readback".into());
    };
    if lib != library || cell != &design.cell || view != "schematic" {
        return Err("Readback returned a different cellview".into());
    }
    let ports = ports.as_array().ok_or("Missing OA ports")?;
    let devices = devices.as_array().ok_or("Missing OA devices")?;
    if ports.len() != design.ports.len() || devices.len() != design.instances.len() {
        return Err("Readback returned an unexpected port or device count".into());
    }
    for port in &design.ports {
        if !ports.contains(&json!([port.name, port.direction, port.name])) {
            return Err(format!(
                "OA port direction or net differs for {}",
                port.name
            ));
        }
    }
    for mos in &design.instances {
        let row = devices
            .iter()
            .find(|row| row[0] == mos.name)
            .ok_or_else(|| format!("Missing OA MOS {}", mos.name))?;
        let terms = row[3].as_array().ok_or("Missing OA device terminals")?;
        if row[1] != design.pdk_library || row[2] != mos.cell || row[4][0] != mos.cell {
            return Err(format!("OA master or CDF model differs for {}", mos.name));
        }
        if terms.len() != 4
            || mos
                .pins
                .iter()
                .any(|(pin, net)| !terms.contains(&json!([pin, net])))
        {
            return Err(format!("OA D/G/S/B connectivity differs for {}", mos.name));
        }
        let params = row[4]
            .as_array()
            .filter(|values| values.len() == 6)
            .ok_or("Incomplete OA CDF parameters")?;
        for ((key, expected), actual) in dimensions(mos).iter().zip(&params[1..]) {
            let expected = quantity(expected).ok_or("Invalid design dimension")?;
            if !actual
                .as_str()
                .and_then(quantity)
                .is_some_and(|value| (value - expected).abs() <= expected.abs() * 1e-12)
            {
                return Err(format!("OA CDF dimension differs for {}.{key}", mos.name));
            }
        }
    }
    Ok(())
}

fn verify_sources<'a>(
    sources: Option<&'a str>,
    definition: &str,
    netlist: &str,
) -> Result<&'a str, String> {
    let (saved_definition, actual) = sources
        .and_then(|text| text.split_once("\nic-agent-opamp-input.scs\n"))
        .ok_or("Missing saved Spectre design and netlist")?;
    let mut lines = actual.splitn(3, '\n');
    let language = lines.next();
    let model = lines.next().filter(|line| line.starts_with("include "));
    if saved_definition != definition
        || language != Some("simulator lang=spectre")
        || model.is_none()
        || lines.next().and_then(|body| body.strip_suffix('\n')) != Some(netlist)
    {
        return Err(
            "The saved Spectre circuit differs from the bundled electrical definition".into(),
        );
    }
    Ok(model.expect("verified include"))
}

pub(super) fn materialize(
    ssh: Option<&str>,
    run: &str,
    design: &Design,
    netlist: &str,
    sources: Option<&str>,
) -> Value {
    build_oa(ssh, run, design, DESIGN, netlist, sources)
}

fn build_oa(
    ssh: Option<&str>,
    run: &str,
    design: &Design,
    definition: &str,
    netlist: &str,
    sources: Option<&str>,
) -> Value {
    let mut stage = "spectre_sources";
    let mut oa = json!({"ok": false});
    let outcome = (|| {
        verify_sources(sources, definition, netlist)?;
        let (directory, suffix) = run
            .rsplit_once("/basic-opamp.")
            .filter(|(directory, suffix)| {
                Path::new(directory).is_absolute()
                    && !directory.chars().any(char::is_control)
                    && suffix.len() == 8
                    && suffix.bytes().all(|c| c.is_ascii_alphanumeric())
            })
            .ok_or("Invalid Spectre run directory for native OA")?;
        let library = format!("AnalogHarnessOpamp_{suffix}");
        let path = format!("{directory}/{library}");
        let file = format!("{path}/{}/schematic/sch.oa", design.cell);
        oa["library"] = json!(library);
        oa["cell"] = json!(design.cell);
        oa["view"] = json!("schematic");
        oa["spectre_run"] = json!(run);

        stage = "drawing_definition";
        let draw = drawing(design, &library, &path)?;
        stage = "bridge";
        with_opamp_ciw(ssh, directory, |eval, bridge| {
            oa["bridge"] = bridge;
            stage = "draw_check_save";
            let check = eval(&draw)?;
            match check.as_slice() {
                [status, errors, warnings] if status == "saved" || status == "check" => {
                    oa["check"] = json!({
                        "errors": errors, "warnings": warnings, "saved": status == "saved"
                    });
                    if status != "saved" || errors != &json!(0) || warnings != &json!(0) {
                        stage = "check";
                        return Err(format!(
                            "Virtuoso Check returned {errors} errors and {warnings} warnings"
                        ));
                    }
                    oa["path"] = json!(file);
                }
                [status, failed_stage] if status == "error" => {
                    stage = match failed_stage.as_str() {
                        Some("library") => "library",
                        Some("drawing") => "drawing",
                        Some("check") => "check",
                        Some("save") => "save",
                        _ => "draw_check_save",
                    };
                    return Err(
                        "Virtuoso could not complete this OA stage. Inspect the bound CIW log."
                            .into(),
                    );
                }
                _ => return Err("Unexpected native OA Check/Save reply".into()),
            }
            stage = "readback";
            let rows = eval(&format!(
                "let((library libraryPath cell pdk) library={} libraryPath={} cell={} pdk={} \
                 unless(isFile({}) error(\"Missing saved sch.oa\")) {READ})",
                literal(&library),
                literal(&path),
                literal(&design.cell),
                literal(&design.pdk_library),
                literal(&file),
            ))?;
            oa["readback"] = json!({"ports": rows.get(3), "devices": rows.get(4),
                "device_columns": ["name", "library", "cell", "terminals", "cdf"],
                "cdf_columns": ["model", "w", "fw", "l", "fingers", "m"]});
            stage = "comparison";
            compare(&rows, design, &library)?;
            let _ = eval(&format!(
                "progn(printf(\"%s\\n\" {}) list(\"ok\"))",
                literal(&format!("Harness: {library}/{}/schematic Check/Save: 0 errors, 0 warnings. Read-only reopen verified.", design.cell)),
            ));
            oa["verification"] = json!({"read_only_reopen": true,
                "ports": design.ports.len(), "mos": design.instances.len(),
                "device_terminals": design.instances.iter().map(|mos| mos.pins.len()).sum::<usize>(),
                "matches_saved_spectre_netlist_and_definition": true});
            Ok(())
        })
    })();
    match outcome {
        Ok(()) => oa["ok"] = json!(true),
        Err(error) => {
            oa["stage"] = json!(stage);
            oa["error"] = json!(error);
        }
    }
    oa
}

fn compare_netlist(raw: &str, design: &Design, library: &str) -> Result<(), String> {
    for header in [
        format!("// Library name: {library}"),
        format!("// Cell name: {}", design.cell),
        "// View name: schematic".to_string(),
    ] {
        if !raw.lines().any(|line| line.trim() == header) {
            return Err(format!("Missing Cadence netlist identity: {header}"));
        }
    }
    let joined = raw.replace("\\\n", " ");
    let mut seen = std::collections::BTreeSet::new();
    for row in joined.lines().map(str::trim) {
        if row.is_empty() || row.starts_with("//") {
            continue;
        }
        let (name, remainder) = row.split_once('(').ok_or("Malformed native MOS row")?;
        let name = name.trim();
        let mos = design
            .instances
            .iter()
            .find(|mos| mos.name == name)
            .filter(|_| seen.insert(name))
            .ok_or_else(|| format!("Unexpected or duplicate Cadence instance {name}"))?;
        let (nodes, model_params) = remainder
            .split_once(')')
            .ok_or("Missing MOS terminal list")?;
        let expected = ["D", "G", "S", "B"].map(|pin| mos.pins[pin].as_str());
        if !nodes.split_whitespace().eq(expected) {
            return Err(format!(
                "Native Spectre D/G/S/B order or connectivity differs for {name}"
            ));
        }
        let mut fields = model_params.split_whitespace();
        if fields.next() != Some(&mos.cell) {
            return Err(format!("Native Spectre model differs for {name}"));
        }
        let params: std::collections::BTreeMap<_, _> = fields
            .map(|field| {
                field
                    .split_once('=')
                    .ok_or("Malformed native MOS parameter")
            })
            .collect::<Result<_, _>>()?;
        for (key, expected) in [
            ("w", mos.w_um * f64::from(mos.fingers) * 1e-6),
            ("l", mos.l_um * 1e-6),
            ("nf", f64::from(mos.fingers)),
            ("m", f64::from(mos.m)),
        ] {
            if !params
                .get(key)
                .and_then(|val| quantity(val))
                .is_some_and(|value| (value - expected).abs() <= expected.abs() * 1e-12)
            {
                return Err(format!("Native Spectre value differs for {name}.{key}"));
            }
        }
    }
    if seen.len() != design.instances.len() {
        return Err("Native Spectre netlist has missing MOS instances".into());
    }
    Ok(())
}

pub(super) fn verify_candidate(
    ssh: Option<&str>,
    run: &str,
    design: &Design,
    definition: &str,
    netlist: &str,
    sources: Option<&str>,
) -> Value {
    let mut oa = build_oa(ssh, run, design, definition, netlist, sources);
    if oa["ok"] != true {
        return oa;
    }
    oa["ok"] = json!(false);
    let mut stage = "cadence_netlist";
    let work = format!("{run}/native-oa");
    let core = format!("cadence/{}/spectre/schematic/netlist", design.cell);
    oa["evidence"] = json!({
        "candidate_design": format!("{run}/design.json"),
        "candidate_netlist": format!("{run}/input.scs"),
        "ocean_script": format!("{work}/create.ocn"),
        "ocean_log": format!("{work}/ocean.log"),
        "native_core": format!("{work}/{core}/netlist"),
        "cadence_input": format!("{work}/{core}/input.scs"),
        "native_testbench": format!("{work}/input.scs"),
        "log": format!("{work}/spectre.log"),
        "console": format!("{work}/console.log"),
        "dc_psf": format!("{work}/psf/bias.dc"),
        "ac_psf": format!("{work}/psf/openloop.ac"),
    });
    let result = (|| {
        let library = oa["library"].as_str().ok_or("Missing OA library")?;
        let table = oa["bridge"]["cds_lib"]
            .as_str()
            .ok_or("Missing CIW library table")?;
        let ciw = oa["bridge"]["ciw_pid"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| oa["bridge"]["ciw_pid"].as_u64().map(|pid| pid.to_string()))
            .ok_or("Missing authenticated CIW PID")?;
        let script = format!(
            "simulator('spectre)\ndesign({} {} \"schematic\" \"r\")\n\
             resultsDir({})\ncreateNetlist(?recreateAll t ?display nil)\nexit()\n",
            literal(library),
            literal(&design.cell),
            literal(&format!("{work}/results")),
        );
        // OCEAN reads cds.lib in its own working directory; bind it to the same
        // table the authenticated CIW uses to read the saved OA cellview.
        let raw = opamp_host(ssh, NETLIST, &[run, &design.cell, &ciw, table], &script)?;
        stage = "native_netlist_comparison";
        compare_netlist(&raw, design, library)?;
        oa["verification"]["native_mos_and_dgsb"] = json!(true);

        stage = "native_fixture";
        let model = verify_sources(sources, definition, netlist)?;
        let model_path = model
            .strip_prefix("include \"")
            .and_then(|text| text.split_once("\" section="))
            .filter(|(_, section)| *section == design.corner)
            .map(|(path, _)| path)
            .ok_or("Missing candidate corner model")?;
        let fixture = netlist
            .lines()
            .skip(design.instances.len())
            .collect::<Vec<_>>()
            .join("\n");
        if !fixture.starts_with("VDD (") {
            return Err("Missing candidate stimulus and analysis fixture".into());
        }
        // The electrically flat Cadence netlist uses vss as a top-level node.
        // Tie it to simulator ground while keeping the original fixture and MOS
        // statements byte-for-byte, including PDK-generated geometry parameters.
        let deck = format!(
            "simulator lang=spectre\n{model}\ninclude \"{core}/netlist\"\n\
             VSS (vss 0) vsource dc=0\n{fixture}\n"
        );
        stage = "native_spectre";
        let stdout = opamp_host(ssh, SIMULATE, &[&work, model_path], &deck)?;
        stage = "native_measurements";
        let receipt = parse_receipt(&stdout, design)?;
        oa["measurements"] = receipt["measurements"].clone();
        oa["conditions"] = receipt["conditions"].clone();
        oa["corner"] = receipt["corner"].clone();
        Ok::<_, String>(())
    })();
    match result {
        Ok(()) => oa["ok"] = json!(true),
        Err(error) => {
            oa["stage"] = json!(stage);
            oa["error"] = json!(error);
        }
    }
    oa
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_sources_must_match_the_simulated_definition() {
        let design: Design = serde_json::from_str(DESIGN).unwrap();
        let body = design.netlist().unwrap();
        let sources = format!(
            "{DESIGN}\nic-agent-opamp-input.scs\nsimulator lang=spectre\ninclude \"tt.lib\" section=tt\n{body}\n"
        );
        assert!(verify_sources(Some(&sources), DESIGN, &body).is_ok());
        let changed = sources.replace("nf=1", "nf=2");
        assert!(verify_sources(Some(&changed), DESIGN, &body).is_err());
        assert!(verify_sources(None, DESIGN, &body).is_err());
    }

    #[test]
    fn native_core_rejects_dimension_and_terminal_order_changes() {
        let design: Design = serde_json::from_str(DESIGN).unwrap();
        let body = design.netlist().unwrap();
        let rows = body
            .lines()
            .take(design.instances.len())
            .collect::<Vec<_>>()
            .join("\n");
        let rows = rows
            .replace(" 0", " vss")
            .replace(" nf=1", " nf=1 \\\n  as=18.6f");
        let raw = format!(
            "// Library name: Test\n// Cell name: {}\n// View name: schematic\n{rows}",
            design.cell,
        );
        assert!(compare_netlist(&raw, &design, "Test").is_ok());
        assert!(compare_netlist(&raw.replace("w=12u", "w=12n"), &design, "Test").is_err());
        assert!(compare_netlist(
            &raw.replace("mirror vinp tail vss", "mirror tail vinp vss"),
            &design,
            "Test",
        )
        .is_err());
    }

    #[test]
    fn saved_oa_readback_must_match_every_terminal_and_cdf_dimension() {
        let design: Design = serde_json::from_str(DESIGN).unwrap();
        let ports: Vec<_> = design
            .ports
            .iter()
            .map(|port| json!([port.name, port.direction, port.name]))
            .collect();
        let devices: Vec<_> = design
            .instances
            .iter()
            .map(|mos| {
                let terminals: Vec<_> = mos
                    .pins
                    .iter()
                    .map(|(pin, net)| json!([pin, net]))
                    .collect();
                let cdf: Vec<_> = std::iter::once(mos.cell.clone())
                    .chain(dimensions(mos).map(|(_, value)| value))
                    .collect();
                json!([mos.name, design.pdk_library, mos.cell, terminals, cdf])
            })
            .collect();
        let rows = vec![
            json!("Test"),
            json!(design.cell),
            json!("schematic"),
            json!(ports),
            json!(devices),
        ];
        assert!(compare(&rows, &design, "Test").is_ok());

        let mut wrong_direction = rows.clone();
        wrong_direction[3][0][1] = json!("output");
        assert!(compare(&wrong_direction, &design, "Test").is_err());

        let mut wrong_connection = rows.clone();
        wrong_connection[4][0][3][0][1] = json!("wrong_net");
        assert!(compare(&wrong_connection, &design, "Test").is_err());

        let mut wrong_width = rows;
        wrong_width[4][0][4][2] = json!("99u");
        assert!(compare(&wrong_width, &design, "Test").is_err());
    }
}
