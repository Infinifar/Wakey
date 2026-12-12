//! Local, single-session MCP over stdio. Only the Docker build enables this feature.
//! No HTTP listener, bearer token, shell commands or arbitrary UDP destinations.
use crate::{WakeError, config::Device, wake_device};
use anyhow::Result;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, BufRead, Read, Write},
};

const LIMIT: u64 = 64 * 1024;
const LATEST: &str = "2025-11-25";

#[derive(Default, PartialEq)]
enum Phase {
    #[default]
    New,
    Negotiated,
    Ready,
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code,"message":message}})
}

fn tools() -> Value {
    json!({"tools":[
        {"name":"list_devices", "description":"List device IDs configured for Wake-on-LAN.",
         "inputSchema":{"type":"object","properties":{},"additionalProperties":false},
         "annotations":{"readOnlyHint":true}},
        {"name":"wake_device","description":"Send one Wake-on-LAN packet to a configured device. A successful send does not verify power-on.",
         "inputSchema":{"type":"object","properties":{"id":{"type":"string","pattern":"^[A-Za-z0-9_-]{1,48}$"}},
            "required":["id"],"additionalProperties":false},
         "annotations":{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":false}}
    ]})
}

fn output(text: &str, failed: bool) -> Value {
    json!({"content":[{"type":"text","text":text}],"isError":failed})
}

async fn dispatch(
    request: Value,
    phase: &mut Phase,
    devices: &BTreeMap<String, Device>,
) -> Option<Value> {
    let id = &request["id"];
    let method = request["method"].as_str();
    if request["jsonrpc"] != "2.0" || method.is_none() {
        return Some(error(&Value::Null, -32600, "Invalid request"));
    }
    if request.get("id").is_none() {
        if method == Some("notifications/initialized") && *phase == Phase::Negotiated {
            *phase = Phase::Ready;
        }
        return None; // Never execute a tool through a notification.
    }
    if !id.is_string() && !id.is_i64() && !id.is_u64() {
        return Some(error(&Value::Null, -32600, "Invalid id"));
    }
    let params = &request["params"];
    let invalid = || Some(error(id, -32602, "Invalid parameters"));
    if request.get("params").is_some() && !params.is_object() {
        return invalid();
    }
    let result = match method {
        Some("ping") => json!({}),
        Some("initialize") if *phase == Phase::New => {
            let version = match params["protocolVersion"].as_str() {
                Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18" | LATEST)) => v,
                Some(_) => LATEST,
                None => return invalid(),
            };
            *phase = Phase::Negotiated;
            json!({"protocolVersion":version,"capabilities":{"tools":{"listChanged":false}},
                   "serverInfo":{"name":"wakey","version":env!("CARGO_PKG_VERSION")}})
        }
        _ if *phase != Phase::Ready => return Some(error(id, -32002, "Not initialized")),
        Some("tools/list") => tools(),
        Some("tools/call") => {
            let args = params.get("arguments");
            if args.is_some_and(|a| !a.is_object()) {
                return invalid();
            }
            let size = args.and_then(Value::as_object).map_or(0, |a| a.len());
            match params["name"].as_str() {
                Some("list_devices") if size == 0 => output(
                    &json!(devices.keys().collect::<Vec<_>>()).to_string(),
                    false,
                ),
                Some("wake_device") if size == 1 => {
                    let Some(key) = params["arguments"]["id"].as_str() else {
                        return invalid();
                    };
                    if let Some(device) = devices.get(key) {
                        match wake_device(device).await {
                            Ok(()) => output("Packet sent. Power state unverified.", false),
                            Err(WakeError::CoolingDown) => {
                                output("Wait three seconds between sends.", true)
                            }
                            Err(_) => output("Send failed.", true),
                        }
                    } else {
                        output("Unknown device ID.", true)
                    }
                }
                _ => return invalid(),
            }
        }
        _ => return Some(error(id, -32601, "Method not found")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

pub async fn serve(devices: BTreeMap<String, Device>) -> Result<()> {
    let mut phase = Phase::New;
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        if input
            .by_ref()
            .take(LIMIT + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            return Ok(());
        }
        anyhow::ensure!(line.len() as u64 <= LIMIT, "MCP message too large");
        let response = match serde_json::from_slice(&line) {
            Ok(message) => dispatch(message, &mut phase, &devices).await,
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(response) = response {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
}
