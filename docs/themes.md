# Theme development

A theme is a directory containing:

- `theme.typ`, exporting `theme(body)`;
- optionally `theme.toml` with default [settings](configuration.md).

```typst
#import "/common.typ": *

#let theme(body) = {
  show heading.where(level: 1): set text(size: 1.3em)
  base(body)
}
```

`common.typ` is Masu's shared layout (title block, abstract, headers,
tables, references); `base(body)` applies it with the resolved settings, which
are also available from `/config.typ`. Both are internal to Masu 0.x and
may change between versions.

```sh
masu build paper.md --theme ./themes/mine
```

The directory must be inside the project root, holds at most 64 files and
16 MiB, and subdirectories are ignored. Themes cannot load Typst packages or
reach the network, but a theme is code that controls what the page says: review
themes you did not write. The theme's hash is recorded in the manifest.

The built-in themes are in
[`crates/masu/themes`](../crates/masu/themes); copy one to start.
