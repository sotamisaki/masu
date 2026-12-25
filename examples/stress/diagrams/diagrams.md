---
title: "Diagrams under strain"
columns: 2
---

Each chart below is meant to be hard to set: long chains, labelled branches, labels over several lines, and many small shapes.

```mermaid
flowchart LR
  n0[Read sources] --> n1[Parse Markdown]
  n1[Parse Markdown] --> n2[Resolve assets]
  n2[Resolve assets] --> n3[Check inputs]
  n3[Check inputs] --> n4[Emit markup]
  n4[Emit markup] --> n5[Lay out pages]
  n5[Lay out pages] --> n6[Balance columns]
  n6[Balance columns] --> n7[Write PDF]
```

Figure: A long chain across {#fig:1}

```mermaid
flowchart TD
  n0[原稿を読む] --> n1[構文を解析]
  n1[構文を解析] --> n2[資料を解決]
  n2[資料を解決] --> n3[入力を確認]
  n3[入力を確認] --> n4[組版命令を生成]
  n4[組版命令を生成] --> n5[ページを構成]
  n5[ページを構成] --> n6[段を揃える]
  n6[段を揃える] --> n7[PDF を出力]
```

Figure: A long chain down {#fig:2}

```mermaid
flowchart TD
  A{出力は同じか} -- はい --> B[完了]
  A -- いいえ --> C{フォントは同じか}
  C -- はい --> D[時刻を確認]
  C -- いいえ --> E[フォントを固定]
  E -.-> A
```

Figure: Branches labelled in Japanese {#fig:3}

```mermaid
flowchart LR
  A{Same bytes?} -- yes --> B[Done]
  A -- no, they differ --> C{Same fonts?}
  C -- yes --> D[Check the clock]
  C -- no --> E[Pin the fonts]
  E --> A
```

Figure: Branches labelled in English {#fig:4}

```mermaid
flowchart TD
  A[Every input is named<br/>and kept beside<br/>the manuscript] -->|checked on<br/>two machines| B[The same bytes<br/>on both of them]
  A --> C[混在する日本語と<br/>English の行]
```

Figure: Labels over several lines {#fig:5}

```mermaid
flowchart TD
  r --> m1((m1))
  m1 --> a1[a1]
  m1 --> b1[b1]
  r --> m2((m2))
  m2 --> a2[a2]
  m2 --> b2[b2]
  r --> m3((m3))
  m3 --> a3[a3]
  m3 --> b3[b3]
  r --> m4((m4))
  m4 --> a4[a4]
  m4 --> b4[b4]
  r --> m5((m5))
  m5 --> a5[a5]
  m5 --> b5[b5]
```

Figure: Many small shapes {#fig:6}

