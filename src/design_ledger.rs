use crate::runtime::{read_json, write_json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};
type Fields = BTreeMap<String, Value>;
#[derive(Default, Deserialize, Serialize)]
struct DesignLedger {
    steps: Vec<Step>,
    hypothesis: Option<String>,
    pivot_reason: Option<String>,
    candidates: Vec<Candidate>,
}
#[derive(Deserialize, Serialize)]
struct Step {
    id: String,
    title: String,
    status: String,
    #[serde(default)]
    note: String,
}
#[derive(Deserialize)]
struct Plan {
    steps: Option<Vec<Step>>,
    hypothesis: Option<String>,
    pivot_reason: Option<String>,
}
#[derive(Deserialize, Serialize)]
struct Candidate {
    id: String,
    label: String,
    params: Fields,
    metrics: Fields,
    out_of_saturation: Vec<String>,
    passed: bool,
    score: Option<f64>,
    run_dir: Option<String>,
}
impl Candidate {
    fn rank(&self) -> f64 {
        self.score
            .or_else(|| {
                self.metrics
                    .values()
                    .filter_map(|m| m["margin"].as_f64())
                    .chain(self.metrics.get("worst_margin").and_then(Value::as_f64))
                    .reduce(f64::min)
            })
            .unwrap_or(f64::NEG_INFINITY)
    }
}
fn numeric(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v["value"].as_f64())
}
fn compare(l: &DesignLedger) -> Value {
    let mut ranked = l.candidates.iter().collect::<Vec<_>>();
    ranked.sort_by(|a, b| {
        b.passed
            .cmp(&a.passed)
            .then_with(|| b.rank().total_cmp(&a.rank()))
    });
    let mut hints = vec![];
    for pair in l.candidates.windows(2).rev().take(3) {
        let (a, b) = (&pair[0], &pair[1]);
        for (p, x) in &a.params {
            let Some((x, y)) = numeric(x).zip(b.params.get(p).and_then(numeric)) else {
                continue;
            };
            if x == y {
                continue;
            }
            for (m, u) in &a.metrics {
                if let Some((u, v)) = numeric(u).zip(b.metrics.get(m).and_then(numeric)) {
                    hints.push(
                        json!({"from":a.id,"to":b.id,"param":p,"metric":m,"slope":(v-u)/(y-x)}),
                    )
                }
            }
        }
    }
    let mut best = f64::NEG_INFINITY;
    let mut stalled = 0;
    for c in &l.candidates {
        if !c.passed || c.rank() <= best {
            stalled += 1
        } else {
            stalled = 0
        }
        if c.passed {
            best = best.max(c.rank())
        }
    }
    json!({"ranked":ranked,"sensitivity_hints":hints,"stagnation_detected":stalled>=3,"recommendation":(stalled>=3).then_some("Inspect saturation margins, adjust bias or pivot topology. Check conflicting limits and report infeasibility if necessary.")})
}
pub(crate) fn run(root: &Path, id: &str, name: &str, args: Value) -> Result<Value, String> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err("Invalid session id".into());
    }
    let dir = root.join("ledgers");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{id}.json"));
    let mut l: DesignLedger = read_json(&path)?.unwrap_or_default();
    match name {
        "ledger_read" => {
            let mut data = json!(l);
            data["comparison"] = compare(&l);
            return Ok(data);
        }
        "candidate_compare" => return Ok(compare(&l)),
        "candidate_record" => {
            let c: Candidate = serde_json::from_value(args).map_err(|e| e.to_string())?;
            if c.id.is_empty() || l.candidates.iter().any(|old| old.id == c.id) {
                return Err("Supply a new candidate id".into());
            }
            l.candidates.push(c)
        }
        _ => {
            let p: Plan = serde_json::from_value(args).map_err(|e| e.to_string())?;
            if let Some(s) = p.steps {
                l.steps = s
            }
            l.hypothesis = p.hypothesis.or(l.hypothesis);
            l.pivot_reason = p.pivot_reason.or(l.pivot_reason)
        }
    }
    write_json(&path, &l)?;
    Ok(
        json!({"steps":l.steps,"hypothesis":l.hypothesis,"pivot_reason":l.pivot_reason,"candidate_count":l.candidates.len()}),
    )
}
pub(crate) fn schemas() -> Vec<Value> {
    let s = json!({"type":"string"});
    let obj = json!({"type":"object"});
    let tool = |name: &str, desc: &str, required: Value, props: Value| json!({"type":"function","function":{"name":name,"description":desc,"parameters":{"type":"object","properties":props,"required":required,"additionalProperties":false}}});
    vec![
tool("design_plan_update","Replace ordered steps or update hypothesis and pivot reason.",json!([]),json!({"steps":{"type":"array","items":{"type":"object","required":["id","title","status"],"properties":{"id":s,"title":s,"status":s,"note":s}}},"hypothesis":s,"pivot_reason":s})),
tool("candidate_record","Append a unique candidate. Key metrics by name with numeric values or {value,margin}. Higher scores win.",json!(["id","label","params","metrics","out_of_saturation","passed"]),json!({"id":s,"label":s,"params":obj,"metrics":obj,"out_of_saturation":{"type":"array","items":s},"passed":{"type":"boolean"},"score":{"type":"number"},"run_dir":s})),
tool("candidate_compare","Rank candidates, check stagnation and inspect recent finite differences. Simultaneous changes confound slopes.",json!([]),json!({})),
tool("virtuoso_skill_sandbox","Create a fresh candidate_ or scratch_ view. Use cv in restricted SKILL expressions. Optional same-library source copy.",json!(["target_lib","target_cell","view","skill_code"]),json!({"target_lib":s,"target_cell":s,"view":s,"source_cell":s,"skill_code":s,"rollback_on_error":{"type":"boolean"}}))]
}
#[test]
fn persisted_comparison() {
    let root = std::env::temp_dir().join(format!("ledger-{}", std::process::id()));
    let call = |n, a| run(&root, "s", n, a).unwrap();
    call("design_plan_update", json!({"hypothesis":"h"}));
    for i in 0..4 {
        let r = call(
            "candidate_record",
            json!({"id":i.to_string(),"label":"sample","params":{"x":i},"metrics":{"m":{"value":2*i,"margin":i}},"passed":i==0,"out_of_saturation":[]}),
        );
        assert_eq!(r["hypothesis"], "h");
    }
    let r = call("candidate_compare", json!({}));
    assert_eq!(r["ranked"][0]["id"], "0");
    assert_eq!(r["ranked"][1]["id"], "3");
    assert_eq!(r["sensitivity_hints"][0]["slope"], 2.0);
    assert_eq!(r["stagnation_detected"], true);
    std::fs::remove_dir_all(root).unwrap();
}
