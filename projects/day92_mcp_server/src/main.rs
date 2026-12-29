use std::io::{self, BufRead, Write};

pub fn handle_jsonrpc(line: &str) -> String {
    if line.contains("\"method\":\"initialize\"") {
        return r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}}}}"#.to_string();
    }
    if line.contains("\"method\":\"tools/list\"") {
        return r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"echo","description":"Echo input text"}]}}"#.to_string();
    }
    if line.contains("\"method\":\"tools/call\"") && line.contains("\"name\":\"echo\"") {
        return r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"echo ok"}]}}"#.to_string();
    }
    r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32601,"message":"Method not found"}}"#
        .to_string()
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }
        let resp = handle_jsonrpc(&line);
        let _ = writeln!(stdout, "{resp}");
        let _ = stdout.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tools_list() {
        let init = handle_jsonrpc(r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#);
        assert!(init.contains("protocolVersion"));
        let list = handle_jsonrpc(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        assert!(list.contains("echo"));
    }

    #[test]
    fn mcp_unknown_method() {
        let err = handle_jsonrpc(r#"{"jsonrpc":"2.0","id":9,"method":"unknown"}"#);
        assert!(err.contains("-32601"));
    }
}
