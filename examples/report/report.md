---
theme: report
title: "Moving the Documentation Build into One Step"
subtitle: "A review for the fictional Example Laboratory"
authors: [{ name: "Alex Example", affiliation: "Example Laboratory" }]
date: "2026-02-10"
abstract: |
  We recommend building every handbook with one command from declared inputs.
  In a two-week trial with invented figures, review time fell from 45 to 12
  minutes per release. The migration needs about six working days.
keywords: [build, documentation, review]
---

## Recommendation

Adopt the single-step build for the handbook first, and for the other
documents after one release has passed without a manual correction. All names
and figures in this report are invented to show the layout.

> [!IMPORTANT]
> The old pipeline stays available until the first release has been compared
> page by page.

## Where the time goes

The current process exports each chapter by hand and joins the files
afterwards. A reviewer cannot tell which sources a given file came from, so
every page is read again after a change.

| Step | Today (min) | Proposed (min) | Who |
|:--|--:|--:|:--|
| Export chapters | 18 | 0 | author |
| Join and number pages | 9 | 0 | author |
| Check fonts | 6 | 1 | reviewer |
| Read changed pages | 12 | 11 | reviewer |
| **Total** | 45 | 12 | |

Table: Time per release, invented figures. {#tbl:time}

Most of the saving in @tbl:time comes from steps that disappear rather than
steps that become faster.

## How the build works

```mermaid
flowchart LR
  A[Markdown] --> C[One build command]
  B[Fonts and settings] --> C
  C --> D[PDF]
  C --> E[Manifest]
  E --> F[Verify later]
  D --> F
```

Figure: Inputs and outputs of the proposed build. {#fig:build}

The manifest records the hash of every input, so a reviewer can rebuild the
file and compare it instead of reading it again (@fig:build).

### What stays manual

- Deciding what the handbook should say.
- Reading the pages that changed.
- Approving a release.

## Risks

| Risk | Likelihood | Mitigation |
|:--|:--|:--|
| A diagram is drawn differently | medium | compare both versions once |
| A font lacks a character | low | the build stops and names it |
| Authors keep a private export | medium | publish only built files |

Table: Risks and their mitigations. {#tbl:risk}

## Plan

1. Move the handbook sources into one directory and remove generated files.
2. Build both versions for one release and compare them page by page.
3. Publish the built file with its manifest.
4. Retire the old pipeline after a release without corrections.

## Cost

The estimate is six working days: two for moving sources, three for
comparison, and one for writing the instructions.
