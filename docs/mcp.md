# MCP integration

`masu mcp --root <dir>` is a Model Context Protocol server on stdio, built
on the official Rust SDK (`rmcp`). It supports the 2026-07-28 revision and the
older `initialize` handshake.

| Tool | Does |
|---|---|
| `validate_document` | check `source` or `markdown`; writes nothing |
| `build_document` | write the PDF and manifest (`output` required with `markdown`) |
| `list_themes` | built-in themes |
| `verify_document` | check a PDF against its manifest, optionally rebuilding |
| `get_environment` | version, renderer, platform, fonts |

Every path is resolved inside `--root`, including after symlinks. There is no
tool that downloads, runs programs or reads arbitrary files. `build_document`
overwrites its output file, so it is annotated as destructive.

## Client configuration

Most clients that launch stdio servers accept:

```json
{
  "mcpServers": {
    "masu": {
      "command": "/absolute/path/to/masu",
      "args": ["mcp", "--root", "/absolute/path/to/project"]
    }
  }
}
```

Claude Code: `claude mcp add masu -- masu mcp --root "$PWD"`.

## ChatGPT

ChatGPT connects to MCP servers over HTTPS, not by starting a local process.
Masu ships **no** HTTP transport, hosting, authentication or plugin
manifest, so it cannot be offered as a ChatGPT plugin or app as it is. Doing so
means running a hosted service that accepts other people's documents, which is a
separate security and operations decision. For ChatGPT, use the
[portable bundle](agent-skill.md) instead.

The server has been exercised by the repository's protocol tests; it has not
been tried in every client, and it is not registered in the MCP Registry.
