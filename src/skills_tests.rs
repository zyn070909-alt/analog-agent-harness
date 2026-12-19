use super::*;

struct Fixture(std::path::PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "ic-agent-skills-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn bundled_and_imported_skills_persist_and_uninstall() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let source = root.join("custom source");
    fs::create_dir(&source).unwrap();
    let markdown = "---\r\nname: local-notes\r\ndescription: >-\r\n  Analyze results\r\n  with local guidance.\r\nmetadata:\r\n  owner: operator\r\n---\r\n# Verify the result\r\n";
    fs::write(source.join("SKILL.md"), markdown).unwrap();

    let initial = catalog_in(root).unwrap();
    assert_eq!(initial[0]["name"], BASIC_OPAMP);
    assert_eq!(initial[0]["installed"], false);
    assert_eq!(install_in(root, BASIC_OPAMP).unwrap()["source"], "bundled");
    assert_eq!(
        install_in(root, source.to_str().unwrap()).unwrap()["source"],
        "local"
    );
    assert!(bundled(source.to_str().unwrap()).is_err());

    let installed_file = root.join("skills/installed.json");
    let mut on_disk: Installed = read_json(&installed_file).unwrap().unwrap();
    on_disk.get_mut(BASIC_OPAMP).unwrap().markdown = "Previous package".into();
    write_json(&installed_file, &on_disk).unwrap();
    fs::remove_file(source.join("SKILL.md")).unwrap();
    let snapshot = installed(root).unwrap();
    assert_eq!(snapshot[BASIC_OPAMP].markdown, BASIC_OPAMP_MARKDOWN);
    assert_eq!(snapshot["local-notes"].markdown, markdown);
    assert_eq!(
        snapshot["local-notes"].description,
        "Analyze results with local guidance."
    );
    assert_eq!(catalog_in(root).unwrap()[0]["installed"], true);
    assert_eq!(remove_in(root, "local-notes").unwrap()["installed"], false);
    assert_eq!(remove_in(root, BASIC_OPAMP).unwrap()["installed"], false);
    assert!(installed(root).unwrap().is_empty());
    assert_eq!(catalog_in(root).unwrap(), initial);
}

#[test]
fn imports_reject_invalid_names_and_cannot_shadow_the_package() {
    let fixture = Fixture::new();
    let source = fixture.0.join("SKILL.md");
    for name in ["../other", BASIC_OPAMP, "a--b"] {
        fs::write(
            &source,
            format!("---\nname: {name}\ndescription: Test invalid input\n---\n"),
        )
        .unwrap();
        assert!(install_in(&fixture.0, fixture.0.to_str().unwrap()).is_err());
    }
    assert!(installed(&fixture.0).unwrap().is_empty());
}

#[test]
fn manifest_validation_and_legacy() {
    let f = Fixture::new();
    let dir = &f.0;
    fs::write(
        dir.join("SKILL.md"),
        "---\nname: custom\ndescription: test\n---\nnotes",
    )
    .unwrap();
    let install = || install_in(dir, dir.to_str().unwrap());
    assert_eq!(install().unwrap()["trust_level"], "docs_only");
    let mut m = json!(bundled(OTA).unwrap().manifest);
    let path = dir.join("manifest.json");
    fs::write(&path, m.to_string()).unwrap();
    assert!(install().is_err());
    m["id"] = json!("custom");
    m["requires"] = json!(["sim.spectre", "unknown"]);
    fs::write(&path, m.to_string()).unwrap();
    assert_eq!(
        install().unwrap()["missing_capabilities"],
        json!(["unknown"])
    );
    m["input_schema"] = json!([]);
    fs::write(path, m.to_string()).unwrap();
    assert!(install().is_err());
}
