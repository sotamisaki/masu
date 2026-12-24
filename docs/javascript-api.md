# JavaScript and TypeScript API

The `masu` package is an ES module for Node 20+ that runs the platform's
executable, installed through the optional dependency
`masu-<os>-<cpu>`. Type declarations are included. Not on npm yet.

```js
import { build, check, verify } from "masu";

const result = await build({ source: "paper.md", output: "paper.pdf", theme: "report",
                             settings: { columns: 2 } });
console.log(result.pages, result.sha256);

await check({ markdown: "# Title\n\nText." });
const { ok } = await verify("paper.pdf", { rebuild: true });
```

Errors are `MasuError` with `exitCode` and `diagnostics`. Options accept an
`AbortSignal`. `MASU_BINARY` selects another executable. `npx masu`
runs the CLI. Installing with `--omit=optional` leaves no executable.
