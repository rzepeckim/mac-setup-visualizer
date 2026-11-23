use serde_json::Value;
use std::process::Command;

fn msv(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_msv"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn dry_run_prints_valid_json_without_a_token() {
    let output = msv(&["sync", "--dry-run", "--nickname", "ci-box"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["dry_run"], true);
    assert_eq!(json["payload"]["nickname"], "ci-box");

    let items = json["payload"]["items"].as_array().unwrap();
    let total: u64 = json["counts"]
        .as_object()
        .unwrap()
        .values()
        .map(|n| n.as_u64().unwrap())
        .sum();
    assert_eq!(total as usize, items.len());
}

#[test]
fn sync_without_token_fails_cleanly() {
    let output = Command::new(env!("CARGO_BIN_EXE_msv"))
        .args(["sync", "--nickname", "ci-box"])
        .env_remove("MSV_TOKEN")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing token"));
}
