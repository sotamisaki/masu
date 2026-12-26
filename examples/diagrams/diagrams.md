---
title: A Document with Mermaid Diagrams
language: en
toc: false
---

# Flow

A ```` ```mermaid ```` code block becomes a diagram when the document is built
(@fig:flow). No SVG file is needed, and neither is a browser or the network.

```mermaid
flowchart TD
  A[Markdown manuscript] --> B{Any diagrams?}
  B -->|Yes| C[Draw them]
  B -->|No| D[Typeset]
  C --> D
  D --> E([PDF])
```

Figure: How a build proceeds {#fig:flow}

# Exchange

With a caption line, a diagram is numbered and can be referred to (@fig:sequence).

```mermaid {width=85%}
sequenceDiagram
  participant U as Author
  participant M as Masu
  participant T as Typst
  U->>M: masu build
  M->>M: Draw diagrams
  M->>T: Text and diagrams
  T-->>M: Pages
  M-->>U: PDF
```

Figure: Building a document with diagrams {#fig:sequence}

# States

```mermaid
stateDiagram-v2
  direction LR
  [*] --> Draft
  Draft --> Review : submit
  Review --> Published : approve
  Review --> Draft : return
  Published --> [*]
```

Figure: States of a document {#fig:state}
