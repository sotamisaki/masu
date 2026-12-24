---
title: "A Tour of Masu"
subtitle: "Every supported construct in one document"
authors:
  - name: "Example Author"
    affiliation: ["Example University", "Example Laboratory"]
    orcid: "0000-0002-1825-0097"
  - name: "Second Author"
    affiliation: "Example Laboratory"
date: "2026-01-15"
doi: "10.1000/182"
abstract: |
  This document exercises the supported Markdown and mathematics. It follows
  Shannon [@shannon1948] only as a citation example.
keywords: [reproducibility, typesetting]
bibliography: references.bib
---

# Text and structure {#sec:text}

Plain text with *emphasis*, **strong**, ~~struck~~, `inline code`, a
[link](https://example.org) and an autolink https://example.org/a_b. Literal
characters survive: # @ $5 and $10, a * b, [brackets], \<angle>, "quotes",
'apostrophes', -- dashes --- and back\\slashes.

See @sec:math, @fig:pipeline and [@tbl:compare]. As @knuth1984 showed
[@shannon1948, p. 3; @knuth1984], line breaking matters.[^long]

- A bullet list
  1. with a nested ordered list
  2. and `code`
<!-- a separate task list -->

- [x] a finished task
- [ ] an open task

> A block quotation
> over two lines.

> [!NOTE]
> Alerts are supported.

## Mathematics {#sec:math}

Inline $a^2 + b^2 = c^2$, \(\alpha \le \beta\) and $f\colon \mathbb{R}^n \to \mathbb{R}$.

$$
\int_{-\infty}^{\infty} e^{-x^2} \, dx = \sqrt{\pi}
$$ {#eq:gauss}

\[
\mathbf{A} = \begin{pmatrix} a_{11} & a_{12} \\ a_{21} & a_{22} \end{pmatrix}, \quad
|x| = \begin{cases} x & \text{if } x \ge 0 \\ -x & \text{otherwise} \end{cases}
\]

$$
\begin{aligned}
H(X) &= -\sum_{i=1}^{n} p_i \log_2 p_i \\
     &\le \log_2 n, \qquad \left( \frac{1}{2} \right)^{10} = \frac{1}{1024}
\end{aligned}
$$ {#eq:entropy}

```math
\hat{\theta} = \operatorname*{arg\,max}_{\theta} \prod_{i} p(x_i \mid \theta), \quad \binom{n}{k}, \quad \sqrt[3]{8} = 2, \quad \vec{v} \cdot \overline{AB}
```

Both @eq:gauss and @eq:entropy carry numbers.

## Figures, tables and code

![The processing pipeline.](figure.svg){#fig:pipeline width=80%}

| Approach | Offline | Deterministic | Notes that are long enough to need wrapping inside the cell |
|:--|:-:|:-:|:--|
| Browser printing | partly | no | Depends on installed fonts and on the browser version in use. |
| Embedded compiler | yes | yes | Fonts and renderer are fixed inside the executable. |

Table: A comparison used as an example. {#tbl:compare}

```rust
fn main() {
    // 日本語のコメント
    println!("hello, {}", 1 + 1);
}
```

<!-- pagebreak -->

# After a page break

A final section, followed by the bibliography.

[^long]: A footnote with *formatting*, $x_1$ and a citation [@knuth1984].
