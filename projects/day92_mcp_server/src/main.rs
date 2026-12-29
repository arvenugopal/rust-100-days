//! Capstone 2: an MCP server over stdio (JSON-RPC 2.0, one message per line).
//!
//! It speaks the initialize-based revision of MCP (2025-11-25 and earlier):
//! `initialize`, `notifications/initialized`, `ping`, `tools/list` and `tools/call`.

use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

pub const SUPPORTED_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;

#[derive(Default)]
pub struct Server {
    /// Version agreed in `initialize`, if the client has sent it.
    pub protocol_version: Option<String>,
}

impl Server {
    /// Handle one line from stdin. Returns `None` for notifications, which get no reply.
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let msg: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                return Some(error(
                    Value::Null,
                    PARSE_ERROR,
                    &format!("Parse error: {e}"),
                ))
            }
        };
        if msg.get("jsonrpc") != Some(&json!("2.0")) {
            let id = msg.get("id").cloned().unwrap_or(Value::Null);
            return Some(error(id, INVALID_REQUEST, "jsonrpc must be \"2.0\""));
        }
        let Some(method) = msg.get("method").and_then(Value::as_str) else {
            let id = msg.get("id").cloned().unwrap_or(Value::Null);
            return Some(error(id, INVALID_REQUEST, "missing method"));
        };
        let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));

        // No id means a notification: act on it, never answer it.
        let id = msg.get("id").cloned()?;

        let reply = match method {
            "initialize" => Ok(self.initialize(&params)),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(tools_list()),
            "tools/call" => tools_call(&params),
            other => Err((METHOD_NOT_FOUND, format!("Method not found: {other}"))),
        };
        Some(match reply {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string(),
            Err((code, message)) => error(id, code, &message),
        })
    }

    fn initialize(&mut self, params: &Value) -> Value {
        // Use the client's version if we support it, otherwise offer our latest.
        let requested = params.get("protocolVersion").and_then(Value::as_str);
        let version = match requested {
            Some(v) if SUPPORTED_VERSIONS.contains(&v) => v,
            _ => SUPPORTED_VERSIONS[0],
        };
        self.protocol_version = Some(version.to_string());
        json!({
            "protocolVersion": version,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "rust-100-days-mcp", "version": env!("CARGO_PKG_VERSION") }
        })
    }
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "echo",
                "description": "Return the given text unchanged.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "text": { "type": "string", "description": "Text to echo back" } },
                    "required": ["text"]
                }
            },
            {
                "name": "word_count",
                "description": "Count the words in the given text.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "text": { "type": "string" } },
                    "required": ["text"]
                }
            }
        ]
    })
}

fn tools_call(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((INVALID_PARAMS, "missing tool name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let text = |args: &Value| -> Result<String, (i64, String)> {
        args.get("text")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or((
                INVALID_PARAMS,
                format!("{name}: argument 'text' (string) is required"),
            ))
    };
    let output = match name {
        "echo" => text(&args)?,
        "word_count" => text(&args)?.split_whitespace().count().to_string(),
        other => return Err((INVALID_PARAMS, format!("Unknown tool: {other}"))),
    };
    Ok(json!({ "content": [{ "type": "text", "text": output }], "isError": false }))
}

fn error(id: Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

fn main() {
    let mut server = Server::default();
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(resp) = server.handle_line(&line) {
            let _ = writeln!(stdout, "{resp}");
            let _ = stdout.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(server: &mut Server, line: &str) -> Value {
        serde_json::from_str(&server.handle_line(line).expect("expected a reply")).unwrap()
    }

    #[test]
    fn initialize_echoes_id_and_negotiates_version() {
        let mut s = Server::default();
        let r = call(
            &mut s,
            r#"{"jsonrpc":"2.0","id":7,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
        );
        assert_eq!(r["id"], 7);
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(s.protocol_version.as_deref(), Some("2025-06-18"));

        let r = call(
            &mut s,
            r#"{"jsonrpc":"2.0","id":"abc","method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
        );
        assert_eq!(r["id"], "abc");
        assert_eq!(r["result"]["protocolVersion"], SUPPORTED_VERSIONS[0]);
    }

    #[test]
    fn notification_gets_no_reply() {
        let mut s = Server::default();
        assert!(s
            .handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none());
    }

    #[test]
    fn tools_list_has_schemas() {
        let r = call(
            &mut Server::default(),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        );
        let tools = r["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0]["name"], "echo");
        assert_eq!(tools[0]["inputSchema"]["required"][0], "text");
    }

    #[test]
    fn echo_returns_the_input_text() {
        let r = call(
            &mut Server::default(),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hello from Rust"}}}"#,
        );
        assert_eq!(r["id"], 3);
        assert_eq!(r["result"]["content"][0]["text"], "hello from Rust");
        assert_eq!(r["result"]["isError"], false);
    }

    #[test]
    fn field_order_and_spacing_do_not_matter() {
        let r = call(
            &mut Server::default(),
            r#"{ "params": { "arguments": { "text": "a b c" }, "name": "word_count" }, "method": "tools/call", "id": 4, "jsonrpc": "2.0" }"#,
        );
        assert_eq!(r["result"]["content"][0]["text"], "3");
    }

    #[test]
    fn errors_use_json_rpc_codes() {
        let mut s = Server::default();
        assert_eq!(call(&mut s, "{not json")["error"]["code"], PARSE_ERROR);
        assert_eq!(
            call(&mut s, r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#)["error"]["code"],
            INVALID_REQUEST
        );
        let r = call(&mut s, r#"{"jsonrpc":"2.0","id":9,"method":"unknown"}"#);
        assert_eq!(r["error"]["code"], METHOD_NOT_FOUND);
        assert_eq!(r["id"], 9);
        let r = call(
            &mut s,
            r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"drop_db"}}"#,
        );
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        let r = call(
            &mut s,
            r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"echo","arguments":{}}}"#,
        );
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn ping_returns_empty_result() {
        let r = call(
            &mut Server::default(),
            r#"{"jsonrpc":"2.0","id":5,"method":"ping"}"#,
        );
        assert_eq!(r["result"], json!({}));
    }
}
