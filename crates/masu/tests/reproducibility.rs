//! Byte-level determinism, the manifest, verification and configuration precedence.

mod support;

use masu::{BuildOptions, Manifest, Renderer, Request, Settings, build, compile, verify};
use support::*;

const DOC: &str = "---\ntitle: Repeatable\ndate: 2026-01-02\nbibliography: r.bib\n---\n# 見出し {#sec:a}\n\n本文 and text [@k]. ![x](a.png){width=2em}\n\n$$x^2$$\n";
const BIB: &str = "@book{k, author={Doe, Jane}, title={T}, year={2000}}\n";

fn sample() -> tempfile::TempDir {
    let dir = project(&[("paper.md", DOC), ("r.bib", BIB)]);
    write(dir.path(), "a.png", PNG);
    dir
}

#[test]
fn identical_bytes_from_different_directories_and_line_endings() {
    let (a, b) = (sample(), sample());
    write(b.path(), "paper.md", format!("\u{feff}{}", DOC.replace('\n', "\r\n")).as_bytes());
    let first = compile(&request(a.path())).unwrap();
    for _ in 0..3 {
        assert_eq!(compile(&request(a.path())).unwrap().pdf, first.pdf);
    }
    assert_eq!(compile(&request(b.path())).unwrap().pdf, first.pdf);
}

#[test]
fn identical_bytes_from_concurrent_builds() {
    let dir = sample();
    let expected = compile(&request(dir.path())).unwrap().pdf;
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| assert_eq!(compile(&request(dir.path())).unwrap().pdf, expected));
        }
    });
}

#[test]
fn source_date_epoch_is_used_only_without_a_date() {
    let dir = project(&[("paper.md", "x")]);
    let at = |epoch| compile(&Request { source_date_epoch: epoch, ..request(dir.path()) }).unwrap().pdf;
    assert_ne!(at(None), at(Some(0)));
    assert_ne!(at(Some(0)), at(Some(86_400)));
    assert_eq!(at(Some(86_400)), at(Some(86_400)));
    let contains = |pdf: &[u8], s: &str| pdf.windows(s.len()).any(|w| w == s.as_bytes());
    assert!(!contains(&at(None), "CreationDate"));
    assert!(contains(&at(Some(0)), "D:19700101000000"));
}

#[test]
fn manifest_is_complete_and_free_of_machine_details() {
    let dir = sample();
    let report = build(&request(dir.path()), &BuildOptions::default()).unwrap();
    let text = std::fs::read_to_string(report.manifest.unwrap()).unwrap();
    for leak in [dir.path().to_str().unwrap(), "/Users/", "/home/", "/var/folders"] {
        assert!(!text.contains(leak), "manifest contains {leak}");
    }
    let m: Manifest = serde_json::from_str(&text).unwrap();
    assert_eq!(m.sources.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["paper.md", "r.bib"]);
    assert_eq!(m.assets[0].path, "a.png");
    assert_eq!(m.output.path, "paper.pdf");
    assert_eq!(m.output.sha256, report.sha256);
    assert!(m.fonts.len() > 8 && !m.reproducibility.system_fonts && !m.reproducibility.network_access);
    // Building again rewrites the same manifest.
    build(&request(dir.path()), &BuildOptions::default()).unwrap();
    assert_eq!(std::fs::read_to_string(dir.path().join("paper.pdf.manifest.json")).unwrap(), text);
}

#[test]
fn verify_detects_each_kind_of_change() {
    let dir = sample();
    let mut req = request(dir.path());
    req.overrides.theme = Some("report".into());
    let out = dir.path().join("out/paper.pdf");
    std::fs::create_dir(dir.path().join("out")).unwrap();
    build(&req, &BuildOptions { output: Some(out.clone()), manifest: None }).unwrap();
    let failed = |rebuild| {
        let r = verify(&out, None, rebuild, None).unwrap();
        r.checks.iter().filter(|c| !c.ok).map(|c| c.name.clone()).collect::<Vec<_>>()
    };
    let full = verify(&out, None, true, None).unwrap();
    assert!(full.ok && full.rebuilt, "{:?}", full.checks);

    write(dir.path(), "r.bib", format!("{BIB}\n").as_bytes());
    assert_eq!(failed(false), ["source:r.bib"]);
    write(dir.path(), "r.bib", BIB.as_bytes());

    std::fs::remove_file(dir.path().join("a.png")).unwrap();
    assert_eq!(failed(true), ["asset:a.png", "rebuild"]);
    write(dir.path(), "a.png", PNG);

    let mut pdf = std::fs::read(&out).unwrap();
    pdf.push(b' ');
    std::fs::write(&out, pdf).unwrap();
    assert_eq!(failed(false), ["output"]);
}

#[test]
fn a_manifest_cannot_point_verification_elsewhere() {
    let dir = sample();
    build(&request(dir.path()), &BuildOptions::default()).unwrap();
    let pdf = dir.path().join("paper.pdf");
    let path = dir.path().join("paper.pdf.manifest.json");
    let mut m: Manifest = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    m.sources[0].path = "../../etc/hosts".into();
    std::fs::write(&path, m.to_json()).unwrap();
    assert!(!verify(&pdf, None, false, None).unwrap().ok);
    let elsewhere = tempfile::tempdir().unwrap();
    m.root = format!("../{}", elsewhere.path().file_name().unwrap().to_str().unwrap());
    std::fs::write(&path, m.to_json()).unwrap();
    assert!(verify(&pdf, None, false, None).is_err());
    // Nor may it widen the root to the whole disk.
    m.root = "../".repeat(64);
    std::fs::write(&path, m.to_json()).unwrap();
    assert!(verify(&pdf, None, false, None).is_err());
}

#[test]
fn caller_beats_front_matter_beats_config() {
    let dir = project(&[
        (
            "masu.toml",
            "[document]\nsource = \"paper.md\"\ntitle = \"config\"\n[layout]\npaper = \"a3\"\ncolumns = 2\ntheme = \"minimal\"\n",
        ),
        ("paper.md", "---\ntitle: front\npaper: a5\n---\nx\n"),
    ]);
    let mut req = Request { root: Some(dir.path().into()), ..Request::default() };
    req.config = Some(dir.path().join("masu.toml"));
    let s = compile(&req).unwrap().manifest.build.settings;
    assert_eq!((s.title.as_deref(), s.paper.as_deref(), s.columns), (Some("front"), Some("a5"), Some(2)));
    assert_eq!(s.theme.as_deref(), Some("minimal"));
    assert_eq!(s.number_headings, Some(false), "theme default");
    req.overrides = Settings { paper: Some("a6".into()), ..Settings::default() };
    assert_eq!(compile(&req).unwrap().manifest.build.settings.paper.as_deref(), Some("a6"));
}

#[test]
fn configuration_mistakes_are_explained() {
    let dir = project(&[
        ("paper.md", "---\ntypo: 1\n---\nx"),
        ("masu.toml", "[layout]\nthme = \"x\"\n[nonsense]\na = 1\n"),
    ]);
    let out = compile(&request(dir.path())).unwrap();
    let warnings: Vec<_> = out.warnings.iter().map(|w| w.message.clone()).collect();
    for name in ["typo", "thme", "nonsense"] {
        assert!(warnings.iter().any(|w| w.contains(name)), "{warnings:?}");
    }
    write(dir.path(), "masu.toml", b"[layout]\ncolumns = \"two\"\n");
    assert_eq!(codes(compile(&request(dir.path()))), ["invalid-config"]);
    write(dir.path(), "masu.toml", b"[layout\n");
    let err = compile(&request(dir.path())).err().unwrap();
    assert_eq!(err.diagnostics[0].line, Some(1));
}

#[test]
fn recorded_renderer_versions_match_the_lock_file() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
    let r = Renderer::current();
    for (name, version) in [
        ("typst", &r.typst),
        ("typst-pdf", &r.typst),
        ("comrak", &r.comrak),
        ("hayagriva", &r.hayagriva),
        ("merman", &r.merman),
    ] {
        assert!(lock.contains(&format!("name = \"{name}\"\nversion = \"{version}\"\n")), "{name} {version}");
    }
}
