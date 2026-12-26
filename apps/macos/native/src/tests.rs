use super::*;
use serde_json::Value;
use std::{fs, net::TcpListener, time::Duration};

fn call(value: Value) -> Value {
    let arg = CString::new(value.to_string()).unwrap();
    // SAFETY: arg lives for this call and the reply is consumed immediately.
    let response = unsafe { CStr::from_ptr(wakey_request(arg.as_ptr())) };
    serde_json::from_slice(response.to_bytes()).unwrap()
}

#[test]
fn swift_boundary_and_lifecycle() {
    let dir = std::env::temp_dir().join(format!("wakey-mac-{}", std::process::id()));
    let initial = call(json!({"op":"load","directory":dir}));
    assert_eq!(initial["computer"]["allow"], json!(["lock"]));
    assert_eq!(initial["hasKey"], false);
    let computer = json!({"id":"office","listen":"127.0.0.1:8788","allow":["lock"]});
    let save = json!({"op":"agent","computer":computer,"start":false,"simulate":true});
    fs::write(dir.join("agent.json"), "broken").unwrap();
    assert!(call(save.clone())["error"].is_string());
    assert_eq!(
        fs::read_to_string(dir.join("agent.json")).unwrap(),
        "broken"
    );
    fs::remove_file(dir.join("agent.json")).unwrap();
    assert_eq!(call(save.clone()), json!({}));
    let key = call(json!({"op":"key"}));
    assert_eq!(key["secret"].as_str().unwrap().len(), 64);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for file in ["control.key", "agent.json", ""] {
            assert_eq!(
                dir.join(file).metadata().unwrap().permissions().mode() & 0o077,
                0
            );
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut start = save.clone();
    start["start"] = json!(true);
    start["computer"]["listen"] = json!(listener.local_addr().unwrap());
    assert_eq!(call(start), json!({}));
    assert!(call(save)["error"].is_string());
    let mut status = Value::Null;
    for _ in 0..150 {
        status = call(json!({"op":"status"}));
        if status["agent"]["error"].is_string() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(status["agent"]["error"].is_string());
    assert!(status.get("secret").is_none());
    let endpoint = listener.local_addr().unwrap().to_string();
    drop(listener);
    assert_eq!(call(json!({"op":"startup"})), json!({}));
    let simulated = json!({"op":"setStartup","agent":true,"bridge":false,"live":false});
    assert_eq!(call(simulated.clone())["live"], false);
    let mut enable = json!({"op":"setStartup","agent":true,"bridge":false,"live":true});
    assert!(call(enable.clone())["error"].is_string());
    enable["computer"] =
        serde_json::from_slice(&fs::read(dir.join("agent.json")).unwrap()).unwrap();
    assert_eq!(call(enable)["live"], true);
    assert_eq!(call(json!({"op":"startup"}))["live"], true);
    assert_eq!(call(simulated)["live"], false);
    assert_eq!(call(json!({"op":"resumeAgent"}))["live"], false);
    for _ in 0..150 {
        status = call(json!({"op":"status"}));
        if status["agent"]["endpoint"] == endpoint {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(status["agent"]["endpoint"], endpoint);
    assert_eq!(call(json!({"op":"stopAgent"})), json!({}));
    assert_eq!(call(json!({"op":"status"}))["agent"], json!({}));
    assert_eq!(call(json!({"op":"key"})), key);
    assert_eq!(call(json!({"op":"quit"})), json!({}));
    fs::remove_dir_all(dir).unwrap();
}
