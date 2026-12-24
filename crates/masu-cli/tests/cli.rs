//! The command line contract: exit codes, streams and JSON.

use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_masu"))
        .args(args)
        .current_dir(dir)
        .env_remove("SOURCE_DATE_EPOCH")
        .output()
        .unwrap()
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stdout)))
}

#[test]
fn init_build_check_verify() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    assert_eq!(code(&run(d, &["init"])), 0);
    assert_eq!(code(&run(d, &["init"])), 2, "init must not overwrite");

    let build = run(d, &["build", "paper.md", "--json"]);
    assert_eq!(code(&build), 0, "{}", json(&build));
    assert!(build.stderr.is_empty());
    assert_eq!(json(&build)["result"]["pages"], 1);
    assert!(d.join("paper.pdf").is_file() && d.join("paper.pdf.manifest.json").is_file());

    // With no argument the project file names the source and output.
    assert_eq!(code(&run(d, &["build", "--output", "other.pdf"])), 0);
    assert_eq!(std::fs::read(d.join("paper.pdf")).unwrap(), std::fs::read(d.join("other.pdf")).unwrap());

    assert_eq!(code(&run(d, &["check", "paper.md"])), 0);
    assert_eq!(code(&run(d, &["verify", "paper.pdf", "--rebuild"])), 0);
    std::fs::write(d.join("paper.pdf"), b"tampered").unwrap();
    let verify = run(d, &["verify", "paper.pdf", "--json"]);
    assert_eq!(code(&verify), 3);
    assert_eq!(json(&verify)["ok"], false);
}

#[test]
fn errors_go_to_stderr_or_json_with_documented_codes() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::write(d.join("bad.md"), "@fig:none\n").unwrap();
    let human = run(d, &["build", "bad.md"]);
    assert_eq!(code(&human), 1);
    assert!(human.stdout.is_empty());
    assert!(String::from_utf8_lossy(&human.stderr).contains("error[missing-reference]"));
    assert!(!d.join("bad.pdf").exists());

    let machine = run(d, &["check", "bad.md", "--json"]);
    assert_eq!(code(&machine), 1);
    assert_eq!(json(&machine)["diagnostics"][0]["code"], "missing-reference");
    assert_eq!(json(&machine)["diagnostics"][0]["line"], 1);

    assert_eq!(code(&run(d, &["build"])), 2);
    assert_eq!(code(&run(d, &["build", "none.md"])), 4);
    assert_eq!(code(&run(d, &["build", "bad.md", "--set", "nope=1"])), 2);
    let usage = run(d, &["build", "--bogus", "--json"]);
    assert_eq!(code(&usage), 2);
    assert_eq!(json(&usage)["ok"], false);
}

#[test]
fn stdin_set_themes_doctor_and_version() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let mut child = Command::new(env!("CARGO_BIN_EXE_masu"))
        .args([
            "build",
            "-",
            "-o",
            "s.pdf",
            "--set",
            "paper=a5",
            "--set",
            "toc=true",
            "--set",
            "title=From stdin",
            "--json",
        ])
        .current_dir(d)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"# Hello\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(code(&out), 0, "{}", json(&out));
    assert!(d.join("s.pdf").is_file());

    assert_eq!(json(&run(d, &["themes", "--json"]))["result"]["themes"].as_array().unwrap().len(), 4);
    assert_eq!(code(&run(d, &["doctor"])), 0);
    let version = run(d, &["--version"]);
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        format!("masu {}", env!("CARGO_PKG_VERSION"))
    );
}
