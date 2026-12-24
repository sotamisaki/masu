# Masu for JavaScript

Reproducible documents, anywhere.

```sh
npm install masu
npx masu build paper.md
```

```ts
import { build, check, verify, MasuError } from "masu";

const result = await build({ source: "paper.md", output: "paper.pdf" });
console.log(result.pages, result.sha256);
console.log((await verify("paper.pdf", { rebuild: true })).ok);
```

The executable comes from a platform package (`masu-<os>-<cpu>`) listed in
`optionalDependencies`. Set `MASU_BINARY` to use another one.

Documentation: https://github.com/sotamisaki/masu
