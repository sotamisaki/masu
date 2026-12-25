---
title: "Where Do the Bytes Differ? Measuring Repeatability in Document Build Pipelines"
subtitle: "An illustrative study with invented data"
authors:
  - name: "Alex Example"
    affiliation: ["Department of Sample Studies, Example University", "Example Laboratory"]
    orcid: "0000-0002-1825-0097"
  - name: "Robin Sample"
    affiliation: "Example Laboratory"
    email: "robin@example.org"
date: "2026-01-15"
abstract: |
  A document that cannot be rebuilt cannot be checked. We describe a small
  protocol for measuring whether a build pipeline returns the same bytes for
  the same inputs, and apply it to four invented pipelines over 120 documents
  each. In this illustration, a pipeline that resolves fonts from the host
  still differs on 61 percent of documents when moved between machines with its
  clock fixed, whereas the pipeline that declares every input differs on none.
  We separate the causes, give a
  simple model for the probability that a build survives a move, and discuss
  what the measurement does not show. All authors, data and references are
  fictional and exist only to exercise typesetting.
keywords: [reproducibility, typesetting, build systems, measurement]
bibliography: references.bib
columns: 2
---

# Introduction {#sec:intro}

Research writing is increasingly produced by programs. A manuscript is kept in
plain text, figures are generated from data, and a build step turns both into a
portable document. The promise is that anyone holding the sources can produce
the document again. In practice the promise is often broken quietly: the second
build succeeds, looks right, and differs.

Differences matter even when they are invisible. A reviewer who is sent a file
and a source tree has no cheap way to tell whether the two belong together. An
archive that stores only sources cannot say which of several renderings was
cited. Prior work has argued that the remedy is to declare every input
[@aoki2023; @garcia2021], and has catalogued the places where undeclared inputs
enter [@castro2024].

This paper asks a narrower question. Given a pipeline, *how often* does the same
source yield different bytes, and *why*? We make three contributions:

1. a measurement protocol that needs nothing but the pipeline and two machines;
2. a classification of differences into four causes, each with a test;
3. an illustration of both on invented data, with the limits stated.

The rest of the paper is organised as follows. @sec:related reviews related
work, @sec:method defines the protocol, @sec:experiments describes the setup,
@sec:results reports the outcome, and @sec:discussion considers what follows.

# Related work {#sec:related}

The study of repeatable builds began with software, where the unit of interest
is a binary. @aoki2023 model a build as a function of its declared inputs and
call it *repeatable* when the function is well defined. Documents add two
difficulties. First, layout depends on font metrics, and font lookup is usually
delegated to the operating system [@fischer2022]. Second, formats such as PDF
have fields for creation time and identifiers that change on every run unless
they are fixed deliberately.

Surveys of rendered output report that most differences have mundane origins
[@castro2024]. Others propose recording a manifest beside each artefact so that
a later reader can name what changed [@hansen2025]. Our protocol is compatible
with such manifests but does not require them, since it compares only bytes.

# Methodology {#sec:method}

## Definitions

Let a pipeline be a function $B$ from a source tree $s$ and an environment $e$
to a sequence of bytes. We call $B$ *repeatable* on $s$ if

$$
B(s, e_1) = B(s, e_2) \quad \text{for all } e_1, e_2 \in E,
$$ {#eq:repeatable}

where $E$ is the set of environments the pipeline claims to support. @eq:repeatable
is a statement about bytes, not about appearance: two files that look the same
and differ in an embedded timestamp do not satisfy it.

We cannot enumerate $E$, so we sample it. For $n$ documents and $k$ environments
the observed rate of difference is

$$
\hat{r} = \frac{1}{n} \sum_{i=1}^{n} \mathbf{1}\left[ \left| \{ B(s_i, e_j) : j \le k \} \right| > 1 \right],
$$ {#eq:rate}

where $\mathbf{1}[\cdot]$ is the indicator function. A document counts once,
however many environments disagree.

## Causes of difference

Each observed difference is assigned to one of four causes. @fig:protocol shows
the order in which the tests are applied; the first test that explains the
difference ends the procedure.

```mermaid
flowchart LR
    A[Two builds differ] --> B{Same machine<br/>differs?}
    B -- yes --> T[Time or randomness]
    B -- no --> C{Fonts<br/>differ?}
    C -- yes --> F[Font resolution]
    C -- no --> D{Tool version<br/>differs?}
    D -- yes --> V[Version drift]
    D -- no --> O[Other]
```

Figure: Order of the tests that assign a difference to a cause. {#fig:protocol}

*Time or randomness* is detected by building twice on one machine. *Font
resolution* is detected by comparing the names and hashes of the embedded fonts.
*Version drift* is detected from the producer string. Whatever remains is
recorded as *other* and inspected by hand.

## A model of survival

Suppose the causes act independently and cause $c$ strikes a given document
with probability $p_c$. The probability that a build survives a move between
machines is then

$$
\begin{aligned}
P(\text{same bytes}) &= \prod_{c=1}^{4} (1 - p_c) \\
                     &\approx 1 - \sum_{c=1}^{4} p_c \qquad \text{for small } p_c.
\end{aligned}
$$ {#eq:survival}

The approximation in @eq:survival overstates the risk slightly, because it
counts a document twice when two causes strike at once. Independence is a
convenience and not a finding: a machine with other fonts often has other tool
versions too.

# Experiments {#sec:experiments}

## Pipelines

We compare four invented pipelines, chosen to represent common designs. They do
not correspond to any particular product.

| Pipeline | Fonts | Timestamps | Tool version |
|:--|:--|:--|:--|
| Browser print | host | host clock | floating |
| Office export | host | host clock | floating |
| TeX distribution | distribution | configurable | pinned by year |
| Embedded compiler | bundled | from input | pinned in binary |

Table: Design of the four pipelines compared. {#tbl:pipelines}

## Documents and environments

Each pipeline renders 120 documents: 40 short notes, 40 articles with equations
and tables, and 40 reports with figures. Every document is built in three
environments, which differ in operating system and installed fonts, and a
second time in the first of them. Comparing environments takes
$4 \times 120 \times 3 = 1440$ builds and the repeat another
$4 \times 120 = 480$, which makes $4 \times 120 \times (2 + 1 + 1) = 1920$
builds in all.

A build that fails is recorded separately and excluded from @eq:rate. We fix the
locale in all environments, since locale affects date formatting and sorting and
would otherwise be confused with font resolution.

## Procedure

For each document we build twice in the first environment and once in each of
the others. Files are compared by their SHA-256 digest. A minimal driver is:

```sh
for doc in corpus/*.md; do
  name=$(basename "$doc" .md)
  for run in linux linux-2 macos windows
  do
    run-in "${run%-2}" build "$doc" \
      -o "out/$run/$name.pdf"
  done
done
sha256sum out/*/*.pdf > digests.txt
```

The driver is deliberately plain. It records nothing about the machine beyond
the name of the environment, so that the digests file can be published as it is.

# Results {#sec:results}

@tbl:results gives the rate of difference by pipeline and cause. Pipelines that
take fonts and time from the host differ on most documents. The distribution
based pipeline differs rarely, and only when its version was not the same. The
embedded compiler did not differ in this illustration.

| Pipeline | Documents | Differing | Rate | Time | Fonts | Version |
|:--|--:|--:|--:|--:|--:|--:|
| Browser print | 120 | 108 | 90.0% | 71 | 29 | 8 |
| Office export | 120 | 97 | 80.8% | 52 | 40 | 5 |
| TeX distribution | 120 | 11 | 9.2% | 0 | 2 | 9 |
| Embedded compiler | 120 | 0 | 0.0% | 0 | 0 | 0 |

Table: Documents that differ between environments, by first explaining cause. {#tbl:results}

Because a difference is assigned to the first cause that explains it, the counts
for later causes are lower bounds. In the browser pipeline, for instance, many
documents attributed to time would also have differed in their fonts. When the
clock is fixed, 73 of the 120 documents (61 percent) still differ.[^clock]

The effect of document type is shown in @tbl:types. Reports, which carry more
figures, differ more often under host-dependent pipelines.

| Document type | Browser print | Office export | TeX distribution |
|:--|--:|--:|--:|
| Short note | 82.5 | 70.0 | 5.0 |
| Article | 92.5 | 82.5 | 12.5 |
| Report | 95.0 | 90.0 | 10.0 |

Table: Rate of difference in percent, by document type. {#tbl:types}

@fig:rates shows the same rates side by side. The ordering of the pipelines is
the same for every type of document, so the conclusion does not depend on the
mix of documents in the corpus.

![Rate of difference by document type and pipeline (invented data).](rates.svg){#fig:rates}

## Sensitivity to the number of environments

The observed rate depends on $k$, the number of environments sampled. If a
document differs in any one of the other environments with probability $q$,
independently across environments, the expected rate is

$$
\mathbb{E}[\hat{r}] = 1 - (1 - q)^{k - 1}.
$$ {#eq:sensitivity}

@eq:sensitivity is zero when $q = 0$ whatever the value of $k$, and otherwise
increases with $k$. A study with few environments therefore understates the
rate, and a rate of zero is evidence only about the environments tried. This is
the reason to report the environments beside the number.

> [!NOTE]
> All numbers in this section are invented. They are chosen to be plausible
> enough to read, and must not be quoted as measurements.

# Discussion {#sec:discussion}

The pattern in @tbl:results follows from @tbl:pipelines: each cause appears only
where the corresponding input is left undeclared. This is not surprising, and
that is the point. Repeatability is not a property that needs clever
engineering; it needs a list of inputs that is complete.

A complete list has costs. Bundling fonts enlarges the tool, and pinning
versions delays fixes. A pipeline that accepts only declared inputs must also
refuse some requests that a permissive pipeline would satisfy, such as using a
font that happens to be installed. Whether the trade is worth making depends on
what the document is for. For a draft shared within a group it may not be; for a
record that will be cited it usually is [@garcia2021].

The model in @eq:survival suggests where effort is best spent. Because the terms
add when the probabilities are small, removing the largest cause first gives the
largest gain, and the order of removal can be read from a table like
@tbl:results without further experiments.

## Implications for practice

Three habits follow from the results, none of which needs a new tool.

- *Name the fonts in the project.* A font that is resolved by family name can
  change under a document without any edit to the sources.
- *Take dates from the document.* A date written by the author is an input; the
  time of the build is an accident.
- *Keep the digest with the file.* A reader can then tell whether the file they
  hold is the one that was described, without rebuilding it.

The habits are ordered by what they cost. Recording a digest takes one command,
whereas moving a group to bundled fonts may change the appearance of documents
that already exist, and has to be planned.

# Limitations

The study has limits that would apply even to real data. First, three
environments are a small sample of $E$; a pipeline that agrees on all three may
still differ on a fourth. Second, the protocol compares bytes and says nothing
about whether two differing files mean the same thing to a reader. Third, the
classification stops at the first explanation and therefore undercounts causes
that act together. Finally, the corpus is made of documents that build; sources
that fail on one machine and succeed on another are a different and perhaps
larger problem.

# Conclusion

We described a protocol for measuring whether document builds repeat, a
classification of the causes when they do not, and a simple model that relates
the two. On invented data the difference between designs is large and has an
ordinary explanation: inputs that are not declared vary. The protocol is cheap
enough to run before a pipeline is adopted, and its output is a single file of
digests that others can check.

<!-- bibliography -->

# Appendix A: Recording a build {.unnumbered}

A digest says *that* two files differ, not why. A manifest written beside each
file closes the gap by naming every input. A minimal record holds the following
fields.

| Field | Example | Purpose |
|:--|:--|:--|
| `sources` | path and digest | detect edited text |
| `fonts` | family and digest | detect substitution |
| `renderer` | name and version | detect drift |
| `settings` | resolved values | detect configuration changes |

Table: Fields of a minimal build manifest. {#tbl:manifest}

Comparing two manifests reduces the four tests of @fig:protocol to a comparison
of fields. It does not remove the need to build twice, because time and
randomness leave no trace in the list of inputs.

# Appendix B: Reading a difference {.unnumbered}

When two digests differ, the following order usually finds the reason quickly.

1. Compare the number of pages. A change here means that line breaking moved,
   which points to fonts or to the version of the typesetter.
2. Compare the list of embedded fonts and the size of each.
3. Compare the metadata, in particular dates and identifiers.
4. Compare the text extracted from each page. If it is equal while the bytes
   are not, the difference lies in the container and not in what is printed.

The order goes from the cheapest comparison to the most detailed one. It is a
heuristic for people, and is not part of the protocol of @sec:method.

[^clock]: Fixing the clock removes the first cause and exposes the second. The
    figure of 61 percent is the one quoted in the abstract.
