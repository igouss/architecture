use std::path::PathBuf;
use std::process::Command;

fn run_checks_on(fixture: &str) -> (bool, String) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixture_dir = manifest_dir
        .join("../../tests/fixtures/foundations")
        .join(fixture);
    let bin = env!("CARGO_BIN_EXE_checks");
    let output = Command::new(bin)
        .arg("check")
        .arg(&fixture_dir)
        .output()
        .expect("run checks binary");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.success(), stderr)
}

/// covers: F7.4
#[test]
fn foundation_fixtures_fail_with_expected_rule_ids() {
    for rule in ["F1.1", "F1.5", "F2.12", "F3.1", "F3.2", "F3.3", "F7.6", "F7.7"] {
        let (ok, stderr) = run_checks_on(rule);
        assert!(
            !ok,
            "fixture {rule} should fail checks, but it succeeded"
        );
        assert!(
            stderr.contains(rule),
            "fixture {rule} stderr did not mention {rule}: {stderr}"
        );
    }
}
