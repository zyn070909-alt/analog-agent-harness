use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Args {
    target_lib: String,
    target_cell: String,
    view: String,
    source_cell: Option<String>,
    skill_code: String,
    rollback_on_error: Option<bool>,
}

// Restrict both prefix and infix forms. No reader macros, dynamic calls,
// assignments, file access or handles to other views.
fn validate(a: &Args) -> BridgeResult<()> {
    let target = &a.target_cell;
    for s in [&a.target_lib, target, &a.view]
        .into_iter()
        .chain(&a.source_cell)
    {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("Invalid OA name".into());
        }
    }
    if target.eq_ignore_ascii_case("inv_fix_KMHIBp")
        || a.source_cell
            .as_ref()
            .is_some_and(|s| s.eq_ignore_ascii_case(target))
        || !["candidate_", "scratch_", "new_", "cand_"]
            .iter()
            .any(|p| target.starts_with(p) && target.len() > p.len())
    {
        return Err("Protected or in-place target. Use a fresh candidate_ or scratch_ name".into());
    }
    let code = &a.skill_code;
    if code.trim().is_empty() || code.len() > 16384 {
        return Err("Expected 1-16384 bytes of SKILL".into());
    }
    let mut depth = 0;
    let mut chars = code.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => loop {
                match chars.next() {
                    Some('"') => break,
                    Some(c) if c.is_ascii_graphic() && c != '\\' || c == ' ' => (),
                    _ => return Err("Invalid SKILL string".into()),
                }
            },
            '(' => {
                depth += 1;
                if depth > 32 {
                    return Err("SKILL nesting limit".into());
                }
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("Unbalanced SKILL".into());
                }
            }
            c if c.is_ascii_alphabetic() => {
                let mut word = c.to_string();
                while chars
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
                {
                    word.push(chars.next().unwrap())
                }
                match word.to_ascii_lowercase().as_str() {
                    "system" | "sh" | "csh" | "ipcbeginprocess" | "ipcskillprocess"
                    | "deletefile" | "deletedir" | "exit" => {
                        return Err(format!("Forbidden SKILL primitive {word}"))
                    }
                    _ if matches!(
                        word.as_str(),
                        "cv" | "nil"
                            | "t"
                            | "list"
                            | "car"
                            | "cdr"
                            | "progn"
                            | "error"
                            | "printf"
                            | "dbFindNetByName"
                            | "dbFindAnyInstByName"
                            | "dbCreateNet"
                            | "dbCreateTerm"
                            | "dbCreateRect"
                            | "dbCreatePolygon"
                            | "dbCreatePath"
                            | "dbReplaceProp"
                            | "dbCreateProp"
                            | "dbCreateInstByMasterName"
                    ) =>
                    {
                        ()
                    }
                    _ => return Err(format!("Unsupported SKILL identifier {word}")),
                }
            }
            c if c.is_ascii_whitespace() || c.is_ascii_digit() || ".+-:".contains(c) => (),
            _ => return Err("Unsupported SKILL syntax".into()),
        }
    }
    if depth != 0 {
        return Err("Unbalanced SKILL".into());
    }
    Ok(())
}
pub(crate) fn run(ssh: Option<&str>, project: Option<&str>, a: Args) -> BridgeResult<Value> {
    validate(&a)?;
    let dst = skill_names(&[a.target_lib.clone(), a.target_cell, a.view.clone()]);
    let open = if let Some(source) = a.source_cell {
        let src = skill_names(&[a.target_lib, source, a.view]);
        format!(
            r#"src=dbOpenCellViewByType({src} nil "r")
unless(src && !dbIsCellViewModified(src) error("Missing or dirty source"))
cv=dbCopyCellView(src {dst} nil nil nil)"#
        )
    } else {
        let kind = match a.view.as_str() {
            "layout" => "maskLayout",
            "symbol" => "schematicSymbol",
            v => v,
        };
        format!(r#"cv=dbOpenCellViewByType({dst} "{kind}" "a")"#)
    };
    let rollback = if a.rollback_on_error.unwrap_or(true) {
        "t"
    } else {
        "nil"
    };
    let code = format!(
        r#"
let((cv src owned done outcome snapshot)
 when(ddGetObj({dst}) || dbFindOpenCellViewByName({dst}) error("Target already exists"))
 unwindProtect(
  progn(
   {open}
   unless(cv && cv!=src error("Cannot create candidate"))
   owned=t
   outcome=errset(progn({body}
   ) t)
   unless(outcome error("Candidate failed: %L" errset.errset))
   unless(dbSave(cv) error("Candidate save failed"))
   dbClose(cv)
   cv=dbOpenCellViewByType({dst} nil "r")
   unless(cv error("Cannot reopen candidate"))
   snapshot=list(
    mapcar(lambda((i) list(i~>name i~>libName i~>cellName)) cv~>instances)
    mapcar(lambda((i) list(i~>name mapcar(lambda((p) list(p~>name sprintf(nil "%L" p~>value))) i~>prop))) cv~>instances)
    mapcar(lambda((n) n~>name) cv~>nets)
    mapcar(lambda((term) list(term~>name term~>direction length(term~>pins))) cv~>terminals)
    sprintf(nil "%L" car(outcome)))
   done=t
   snapshot)
  progn(
   when(src dbClose(src))
   if(owned && !done && {rollback} then
     when(cv dbPurge(cv))
     when(ddGetObj({dst}) unless(ddDeleteObj(ddGetObj({dst})) error("Rollback failed")))
   else when(cv dbClose(cv))))))
"#,
        body = a.skill_code
    );
    let mut receipt = eval_skill_inner(ssh, project, &code, None, false, 60, true)?;
    if receipt["ok"] == true {
        let data = skill_list(
            receipt["result"]
                .as_str()
                .ok_or("Missing sandbox result")?
                .as_bytes(),
        )?;
        let [instances, params, nets, pins, result] = data.as_slice() else {
            return Err("Incomplete sandbox readback".into());
        };
        receipt["readback"] =
            json!({"instances":instances,"params":params,"nets":nets,"pins":pins});
        receipt["result"] = result.clone();
    }
    Ok(receipt)
}
#[test]
fn sandbox_policy() {
    let mut a:Args=serde_json::from_value(json!({"target_lib":"lab","target_cell":"candidate_x","view":"schematic","skill_code":"dbCreateNet(cv \"x\")"})).unwrap();
    validate(&a).unwrap();
    for name in [
        "system",
        "sh",
        "csh",
        "ipcBeginProcess",
        "ipcSkillProcess",
        "deleteFile",
        "deleteDir",
        "exit",
        "evalstring",
        "dbOpenCellViewByType",
    ] {
        a.skill_code = format!("({name} \"x\")");
        assert!(validate(&a).is_err())
    }
    a.skill_code = "list(1)".into();
    a.source_cell = Some(a.target_cell.clone());
    assert!(validate(&a).is_err());
    a.target_cell = "inv_fix_KMHIBp".into();
    assert!(validate(&a).is_err());
}
