use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sweep {
    netlist: Option<String>,
    netlist_path: Option<String>,
    pdk_config_path: String,
    measurements: Vec<Metric>,
    corners: Option<Vec<Corner>>,
    include_oppoint_info: Option<bool>,
}
#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Corner {
    name: String,
    corner: String,
    temp_c: f64,
    vdd_param: Option<String>,
    vdd_v: Option<f64>,
}
fn defaults() -> Vec<Corner> {
    [
        ("tt_27c", "tt", 27., 1.2),
        ("ss_85c", "ss", 85., 1.08),
        ("ff_m20c", "ff", -20., 1.32),
    ]
    .into_iter()
    .map(|(name, c, t, v)| Corner {
        name: name.into(),
        corner: c.into(),
        temp_c: t,
        vdd_param: None,
        vdd_v: Some(v),
    })
    .collect()
}
pub(super) fn supply(body: &str, c: &Corner) -> Result<String> {
    let Some(v) = c.vdd_v else {
        return Ok(body.into());
    };
    let key = c.vdd_param.as_deref().unwrap_or("vdd");
    let mut output = String::new();
    let mut found = false;
    let mut local = false;
    for line in body.lines() {
        let code = line_comment(line).0;
        let first = code.split_whitespace().next().unwrap_or("");
        if first == "subckt" {
            local = true
        }
        if first == "ends" {
            local = false
        }
        let mut edited = line.to_string();
        if !local && first == "parameters" {
            for (i, _) in code.match_indices(key) {
                if !code[..i].ends_with(char::is_whitespace) {
                    continue;
                }
                let Some(rest) = code[i + key.len()..].trim_start().strip_prefix('=') else {
                    continue;
                };
                let rest = rest.trim_start();
                let start = code.len() - rest.len();
                let token = rest.split_whitespace().next().unwrap_or("");
                if found
                    || token.is_empty()
                    || !token
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
                {
                    return Err("Expected a unique scalar supply parameter".into());
                }
                edited.replace_range(start..start + token.len(), &v.to_string());
                found = true;
            }
        }
        output += &edited;
        output.push('\n');
    }
    if !found && c.vdd_param.is_some() {
        return Err(format!("Missing supply parameter {key}"));
    }
    Ok(output)
}
fn aggregate(rows: Vec<Value>) -> Value {
    let mut worst = BTreeMap::<String, Value>::new();
    for row in &rows {
        for m in row["metrics"].as_array().into_iter().flatten() {
            let key = m["name"].as_str().unwrap();
            let rank = |x: &Value| {
                x["margin"]
                    .as_f64()
                    .or(x["value"].as_f64())
                    .unwrap_or(f64::NEG_INFINITY)
            };
            if worst.get(key).is_none_or(|old| rank(m) < rank(old)) {
                let mut item = m.clone();
                item["corner"] = row["name"].clone();
                worst.insert(key.into(), item);
            }
        }
    }
    json!({"ok":rows.iter().all(|r|r["ok"]==true),"all_corners_passed":!rows.is_empty()&&rows.iter().all(|r|r["passed"]==true),"corners":rows,"worst_case_metrics":worst})
}
pub(crate) fn sweep(ssh: Option<&str>, project: Option<&str>, a: Sweep) -> Result<Value> {
    let corners = a.corners.unwrap_or_else(defaults);
    let mut names = std::collections::BTreeSet::new();
    if corners.is_empty()
        || a.measurements.is_empty()
        || corners.iter().any(|c| {
            !matches!(c.corner.as_str(), "tt" | "ss" | "ff")
                || c.name.is_empty()
                || !names.insert(&c.name)
                || c.vdd_param.as_ref().is_some_and(|s| {
                    s.is_empty() || !s.bytes().all(identifier_byte) || c.vdd_v.is_none()
                })
        })
    {
        return Err("Invalid sweep corners or measurements".into());
    }
    let mut rows = vec![];
    for c in corners {
        let span = crate::tracing_store::start("spectre", &c.name);
        let mut row = json!({"name":c.name,"conditions":c,"ok":false,"passed":false});
        let result = (|| -> Result<()> {
            let run = simulate(
                ssh,
                project,
                Deck {
                    netlist: a.netlist.clone(),
                    netlist_path: a.netlist_path.clone(),
                    pdk_config_path: Some(a.pdk_config_path.clone()),
                    corner: Some(c.corner.clone()),
                    temp_c: Some(c.temp_c),
                    include_oppoint_info: a.include_oppoint_info.unwrap_or(true),
                },
                Some(&c),
            )?;
            let psf_dir = run["psf_dir"].as_str().unwrap().to_owned();
            row["simulation"] = run;
            if row["simulation"]["ok"] != true {
                return Err("Spectre failed".into());
            }
            let points = op(
                ssh,
                project,
                Points {
                    psf_dir: psf_dir.clone(),
                },
            )?;
            let saturated =
                points["total_device_count"] != 0 && points["out_of_saturation"] == json!([]);
            row["operating_points"] = points;
            let metrics = measure(
                ssh,
                project,
                Request {
                    psf_dir,
                    measurements: a.measurements.clone(),
                },
            )?;
            row["metrics"] = metrics["metrics"].clone();
            row["passed"] = json!(saturated && metrics["all_passed"] == true);
            row["ok"] = json!(true);
            Ok(())
        })();
        if let Err(e) = result {
            row["error"] = json!(e)
        }
        crate::tracing_store::finish_with_error(
            &span,
            if row["ok"] == true { "ok" } else { "error" },
            row["error"].as_str(),
        );
        rows.push(row)
    }
    Ok(aggregate(rows))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parameterization() {
        let c = defaults();
        assert_eq!(
            supply("parameters x=1 vdd = 1.2 y=3 // vdd=2", &c[1]).unwrap(),
            "parameters x=1 vdd = 1.08 y=3 // vdd=2\n"
        );
        assert_eq!(c[2].temp_c, -20.);
    }
    #[test]
    fn worst_margin() {
        let r = aggregate(vec![
            json!({"name":"a","passed":true,"metrics":[{"name":"p","value":1,"margin":2}]}),
            json!({"name":"b","passed":false,"metrics":[{"name":"p","value":4,"margin":-1}]}),
        ]);
        assert_eq!(r["worst_case_metrics"]["p"]["corner"], "b");
        assert_eq!(r["all_corners_passed"], false);
    }
    #[test]
    #[ignore = "requires Spectre and P0_PVT_JSON"]
    fn live_pvt() {
        let a = serde_json::from_str(&std::env::var("P0_PVT_JSON").unwrap()).unwrap();
        let r = sweep(None, Some("."), a).unwrap();
        println!("PVT={r}");
        assert_eq!(r["ok"], true);
    }
}
