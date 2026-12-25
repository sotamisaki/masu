---
title: "Example Wire Protocol"
subtitle: "Version 0.1 (example document)"
authors: "Example Working Group"
date: "2026-03-01"
theme: specification
---

# Scope

This example specification defines a *fictional* message format.

# Conventions

The key words MUST, SHOULD and MAY are used as described in RFC 2119.

# Message format {#sec:format}

Each message starts with a fixed header, shown in @tbl:header.

| Offset | Size | Field | Meaning |
|---:|---:|:--|:--|
| 0 | 2 | `magic` | Constant `0x4450` |
| 2 | 1 | `version` | Protocol version |
| 3 | 1 | `flags` | Reserved, MUST be zero |
| 4 | 4 | `length` | Payload length in bytes |

Table: Header fields. {#tbl:header}

## Length limits

A receiver MUST reject a payload longer than $2^{24}$ bytes.

```text
+--------+---------+-------+--------+---------+
| magic  | version | flags | length | payload |
+--------+---------+-------+--------+---------+
```

# Security considerations

Implementations SHOULD bound memory use as described in [Length limits](#length-limits).
