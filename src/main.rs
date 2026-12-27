//! Terminal Emulator Extension JSON-RPC 2.0 extension entrypoint.

use serde_json::{Value, json};
use std::io::{BufRead, Write};

const MANIFEST_JSON: &str = include_str!("../manifest.json");

pub fn handle(req: &Value) -> Value {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    match req.get("method").and_then(Value::as_str).unwrap_or("") {
        "initialize" | "manifest" => json!({"jsonrpc":"2.0","id":id,"result":serde_json::from_str::<Value>(MANIFEST_JSON).unwrap_or(Value::Null)}),
        "ping" | "shutdown" => json!({"jsonrpc":"2.0","id":id,"result":{"ok":true}}),
        other => json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":format!("unsupported: {other}")}}),
    }
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if let Ok(req) = serde_json::from_str::<Value>(&line) {
            let stop = req.get("method").and_then(Value::as_str) == Some("shutdown");
            let _ = writeln!(out, "{}", handle(&req));
            let _ = out.flush();
            if stop { break; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_valid() {
        let r = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"}));
        assert_eq!(r["result"]["id"], "ext-terminal");
    }
}
