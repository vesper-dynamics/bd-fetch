//! Public command interface with no actual hardware dependency for discovery.
use std::process::Command;
fn run(args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new(env!("CARGO_BIN_EXE_bdfetch"))
        .args(args)
        .output()
}
#[test]
fn discovery_and_errors() -> Result<(), Box<dyn std::error::Error>> {
    let output = run(&["--describe"])?;
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(value["result_schema"], "bd.fetch.v1");
    assert_eq!(run(&["--sections", "invalid"])?.status.code(), Some(2));
    assert!(run(&["--help"])?.status.success());
    Ok(())
}
#[test]
fn json_has_no_ansi_and_section_selection_is_stable() -> Result<(), Box<dyn std::error::Error>> {
    let output = run(&[
        "--format",
        "json",
        "--sections",
        "memory",
        "--color",
        "always",
        "--logo",
        "always",
    ])?;
    assert!(output.status.success());
    assert!(!output.stdout.contains(&0x1b));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(value["collected"], serde_json::json!(["memory"]));
    assert!(value["gpu"].is_null());
    assert!(value["system"].is_null());
    let plain = run(&["--sections", "memory", "--no-logo"])?;
    assert!(plain.status.success());
    assert!(!plain.stdout.contains(&0x1b));
    assert!(!String::from_utf8_lossy(&plain.stdout).contains("BABY DRAGON"));
    Ok(())
}
