//! Path traversal, symlinks, remote resources, unsafe links and resource limits.

mod support;

use masu::{BuildOptions, Request, build, compile};
use support::*;

fn in_project(markdown: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let outer = tempfile::tempdir().unwrap();
    write(outer.path(), "secret.png", PNG);
    write(outer.path(), "secret.bib", b"@book{k, title={secret}}");
    write(outer.path(), "project/paper.md", markdown.as_bytes());
    let project = outer.path().join("project");
    (outer, project)
}

fn denied(markdown: &str, code: &str) {
    let (_guard, project) = in_project(markdown);
    assert_eq!(codes(compile(&request(&project))), [code], "{markdown}");
}

#[test]
fn resources_outside_the_root_are_refused() {
    denied("![x](../secret.png)", "path-denied");
    denied("![x](%2e%2e/secret.png)", "path-denied");
    denied("![x](/etc/hosts)", "path-denied");
    denied("---\nbibliography: ../secret.bib\n---\n[@k]", "path-denied");

    // An absolute path to a file that exists: what is absent differs by system.
    let (guard, project) = in_project("");
    let outside = guard.path().join("secret.bib").display().to_string().replace('\\', "/");
    write(&project, "paper.md", format!("---\nbibliography: '{outside}'\n---\nx").as_bytes());
    assert_eq!(codes(compile(&request(&project))), ["path-denied"], "{outside}");
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_leave_the_root() {
    let (guard, project) = in_project("![x](link.png)");
    std::os::unix::fs::symlink(guard.path().join("secret.png"), project.join("link.png")).unwrap();
    assert_eq!(codes(compile(&request(&project))), ["path-denied"]);
}

#[cfg(unix)]
#[test]
fn special_files_are_not_read() {
    let (_guard, project) = in_project("![x](pipe.png)");
    let status = std::process::Command::new("mkfifo").arg(project.join("pipe.png")).status().unwrap();
    assert!(status.success());
    assert!(compile(&request(&project)).is_err());
}

#[test]
fn remote_and_embedded_images_are_refused() {
    for url in [
        "https://example.org/x.png",
        "http://127.0.0.1/x.png",
        "//example.org/x.png",
        "data:image/png;base64,AA==",
        "file:///etc/hosts",
    ] {
        denied(&format!("![x]({url})"), "remote-image");
    }
}

#[test]
fn svg_cannot_pull_in_files_outside_the_document_set() {
    let (guard, project) = in_project("![x](a.svg)");
    let outside = guard.path().join("secret.png");
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><image href=\"{}\" width=\"10\" height=\"10\"/><image href=\"../secret.png\" width=\"10\" height=\"10\"/><image href=\"https://example.org/t.png\" width=\"1\" height=\"1\"/></svg>",
        outside.display()
    );
    write(&project, "a.svg", svg.as_bytes());
    let with = compile(&request(&project)).map(|o| o.pdf);
    // Whether rejected or rendered blank, the outside file must have no effect.
    std::fs::write(&outside, b"changed").unwrap();
    let without = compile(&request(&project)).map(|o| o.pdf);
    assert_eq!(with.ok(), without.ok());
}

#[test]
fn unsafe_link_schemes_are_refused() {
    for url in ["javascript:alert(1)", "file:///etc/passwd", "vbscript:x", "data:text/html,x", "JaVaScRiPt:x"]
    {
        fails(&format!("[x]({url})"), "unsafe-link");
    }
}

#[test]
fn oversized_input_is_refused() {
    let big = "a".repeat(9 * 1024 * 1024);
    assert_eq!(codes(run(&big)), ["resource-limit"]);
    fails(&format!("{}x", "> ".repeat(500)), "resource-limit");
}

#[test]
fn image_bombs_are_refused() {
    let (_guard, project) = in_project("![x](big.png)");
    let mut png = PNG.to_vec();
    png[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    png[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    write(&project, "big.png", &png);
    assert_eq!(codes(compile(&request(&project))), ["resource-limit"]);
}

#[test]
fn a_document_cannot_choose_where_output_goes() {
    let (guard, project) = in_project("---\noutput: ../owned.pdf\n---\nx");
    let report = build(&request(&project), &BuildOptions::default()).unwrap();
    assert!(report.warnings.iter().any(|w| w.code == "unknown-field"));
    assert!(!guard.path().join("owned.pdf").exists());

    write(&project, "masu.toml", b"[document]\noutput = \"../owned.pdf\"\n");
    assert_eq!(codes(compile(&request(&project))), ["path-denied"]);
    write(&project, "masu.toml", b"[document]\nsource = \"../secret.bib\"\n");
    let req = Request { root: Some(project.clone()), ..Request::default() };
    assert_eq!(codes(compile(&req)), ["path-denied"]);
}

#[test]
fn output_must_be_a_pdf_and_never_follows_a_symlink() {
    let (guard, project) = in_project("x");
    let options = |p: std::path::PathBuf| BuildOptions { output: Some(p), manifest: None };
    assert!(build(&request(&project), &options(project.join("paper.md"))).is_err());
    assert_eq!(std::fs::read_to_string(project.join("paper.md")).unwrap(), "x");
    #[cfg(unix)]
    {
        let victim = guard.path().join("secret.bib");
        let before = std::fs::read(&victim).unwrap();
        std::os::unix::fs::symlink(&victim, project.join("out.pdf")).unwrap();
        build(&request(&project), &options(project.join("out.pdf"))).unwrap();
        assert_eq!(std::fs::read(&victim).unwrap(), before);
    }
}

#[test]
fn the_dependency_graph_contains_no_network_client() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
    for name in ["reqwest", "ureq", "hyper", "curl", "openssl", "native-tls", "rustls"] {
        assert!(!lock.contains(&format!("name = \"{name}\"\n")), "{name} is linked in");
    }
}
