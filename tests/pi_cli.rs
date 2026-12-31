//! The `automated_prompts` config block through the binary.

mod common;

use std::fs;

use tempfile::tempdir;

#[test]
fn automated_prompts_reach_the_pi_reader_and_mistakes_stop_the_run() {
    let temporary = tempdir().unwrap();
    let history = temporary.path().join("pi-sessions");
    // Its one prompt says "go".
    common::pi_session(&history, "s1", temporary.path(), "pi-test", 10);
    let config = temporary.path().join("config.json");
    let base: Vec<String> = [
        "--no-git",
        "--no-cache",
        "--no-progress",
        "--no-default-events",
        "--no-update-check",
        "--provider",
        "pi",
        "--history",
        &format!("pi={}", history.display()),
        "--config",
        config.to_str().unwrap(),
        "--month",
        "2026-03",
        "--format",
        "json",
    ]
    .map(String::from)
    .to_vec();

    for (block, prompts) in [(r#"{"pi": ["stop"]}"#, 1), (r#"{"pi": ["go"]}"#, 0)] {
        fs::write(&config, format!(r#"{{"automated_prompts": {block}}}"#)).unwrap();
        let report = common::report_json(&base, &[]);
        assert_eq!(prompts, report["summary"]["prompt_signal_count"], "{block}");
        assert_eq!(1, report["summary"]["session_count"], "{block}");
    }

    fs::write(&config, r#"{"automated_prompts": {"pie": ["go"]}}"#).unwrap();
    let error = common::failure(&base, &[]);
    assert!(error.contains("automated_prompts"), "{error}");
    assert!(error.contains("pie"), "{error}");
}
