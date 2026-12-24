# Rust API

The `masu` library crate is the implementation every other interface uses.
It is not on crates.io yet; use a path or git dependency.

```rust,no_run
use masu::{BuildOptions, Request};

fn main() -> Result<(), masu::Error> {
    let request = Request { source: Some("paper.md".into()), ..Default::default() };
    let report = masu::build(&request, &BuildOptions::default())?;
    println!("{} {}", report.output.display(), report.sha256);
    Ok(())
}
```

| Item | Purpose |
|---|---|
| `compile(&Request) -> Output` | PDF bytes, page count, warnings, manifest; writes nothing |
| `build(&Request, &BuildOptions) -> BuildReport` | write the PDF and manifest |
| `verify(pdf, manifest, rebuild, root) -> VerifyReport` | check a build |
| `themes()`, `environment()`, `manifest_path()`, `VERSION` | information |
| `Request` | `source` or `markdown`, `config`, `root`, `overrides: Settings`, `font_dirs`, `source_date_epoch` |
| `Error` | `kind` (`Document`, `Usage`, `Io`) and `diagnostics` |

The `bundled-fonts` feature embeds Noto CJK JP and Source Sans 3 and needs the
files from `scripts/fetch-fonts.sh`. Without it (the default) only the fonts that
come with `typst-assets` are available, so Japanese needs `font_dirs`, and
output differs from the command line.
