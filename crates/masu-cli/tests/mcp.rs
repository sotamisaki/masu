//! The MCP server, driven over stdio with both protocol styles.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Send the requests one at a time, collecting a reply for each that has an id.
fn session(root: &Path, messages: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_masu"))
        .args(["mcp", "--root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut replies = Vec::new();
    for message in messages {
        writeln!(stdin, "{message}").unwrap();
        if message.get("id").is_some() {
            let mut line = String::new();
            stdout.read_line(&mut line).unwrap();
            replies.push(serde_json::from_str(&line).expect("stdout carries only JSON-RPC"));
        }
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    replies
}

fn call(id: u32, name: &str, arguments: Value, meta: Option<&Value>) -> Value {
    let mut params = json!({ "name": name, "arguments": arguments });
    if let Some(meta) = meta {
        params["_meta"] = meta.clone();
    }
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params })
}

#[test]
fn initialize_handshake_clients_can_build_and_verify() {
    let dir = tempfile::tempdir().unwrap();
    let replies = session(
        dir.path(),
        &[
            json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            call(1, "build_document", json!({ "markdown": "# Hi", "output": "a.pdf" }), None),
            call(2, "verify_document", json!({ "pdf": "a.pdf" }), None),
            call(3, "build_document", json!({ "markdown": "x", "output": "../escape.pdf" }), None),
            call(4, "validate_document", json!({ "markdown": "@fig:none" }), None),
            call(5, "validate_document", json!({ "source": "/etc/hosts" }), None),
            call(6, "validate_document", json!({ "markdown": "![x](/etc/hosts)" }), None),
        ],
    );
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "masu");
    let result = |i: usize| &replies[i]["result"]["structuredContent"];
    assert_eq!(result(1)["ok"], true, "{}", replies[1]);
    assert_eq!(result(2)["ok"], true);
    for i in [3, 4, 5, 6] {
        assert_eq!(replies[i]["result"]["isError"], true, "{}", replies[i]);
    }
    assert_eq!(result(4)["diagnostics"][0]["code"], "missing-reference");
    assert!(!dir.path().parent().unwrap().join("escape.pdf").exists());
}

#[test]
fn stateless_clients_can_discover_and_call() {
    let dir = tempfile::tempdir().unwrap();
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "t", "version": "1" }
    });
    let replies = session(
        dir.path(),
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover", "params": { "_meta": meta } }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": { "_meta": meta } }),
            call(3, "list_themes", json!({}), Some(&meta)),
            call(4, "get_environment", json!({}), Some(&meta)),
        ],
    );
    assert!(replies[0]["result"]["supportedVersions"].as_array().unwrap().contains(&json!("2026-07-28")));
    let mut tools: Vec<_> = replies[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    tools.sort();
    assert_eq!(
        tools,
        ["build_document", "get_environment", "list_themes", "validate_document", "verify_document"]
    );
    assert_eq!(replies[2]["result"]["structuredContent"]["themes"].as_array().unwrap().len(), 4);
    assert_eq!(
        replies[3]["result"]["structuredContent"]["environment"]["masu_version"],
        env!("CARGO_PKG_VERSION")
    );
}
