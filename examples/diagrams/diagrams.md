---
title: Mermaid の図を含む文書
language: ja
toc: false
---

# 処理の流れ

```` ```mermaid ```` のコードブロックは、ビルド時に図になる（@fig:flow）。
SVG ファイルを用意する必要はなく、ブラウザもネットワークも使わない。

```mermaid
flowchart TD
  A[原稿 Markdown] --> B{図がある?}
  B -->|はい| C[図を描画]
  B -->|いいえ| D[組版]
  C --> D
  D --> E([PDF])
```

Figure: ビルドの流れ {#fig:flow}

# やり取り

キャプションの行を付けると、番号が振られて参照できる（@fig:sequence）。

```mermaid {width=85%}
sequenceDiagram
  participant U as 利用者
  participant M as Masu
  participant T as Typst
  U->>M: masu build
  M->>M: 図を描画
  M->>T: 本文と図
  T-->>M: ページ
  M-->>U: PDF
```

Figure: 図を含む文書のビルド {#fig:sequence}

# 状態

```mermaid
stateDiagram-v2
  direction LR
  [*] --> 下書き
  下書き --> レビュー : 提出
  レビュー --> 公開 : 承認
  レビュー --> 下書き : 差し戻し
  公開 --> [*]
```

Figure: 文書の状態 {#fig:state}
