//! Command-line entry point for the desktop companion.
use anyhow::{Context, Result};
use std::{env, fs};
use wakey_agent::{serve, settings};
use wakey_control::{console, parse_key};

fn setup() -> Result<()> {
    eprintln!("Wakey · 被控电脑  {}", env::current_dir()?.display());
    if !std::path::Path::new("agent.json").try_exists()? {
        let id = console::prompt("设备 ID，与桥接端保持一致", "desk")?;
        let ip = console::prompt("本机局域网 IPv4，可用 ipconfig 查看", "填写本机地址")?;
        let json = serde_json::json!({
            "id": id, "listen": format!("{ip}:8788"), "allow": ["lock"]
        })
        .to_string();
        settings(&json)?;
        console::save_new("agent.json", &json)?;
    }
    console::ensure_secret("control.key")
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    console::finish(run().await)
}

async fn run() -> Result<()> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let panel = args.len() == 2 && args[1] == "--panel";
    if panel {
        args.pop();
    }
    let setup_only = args == ["--setup"];
    let simulate = match args.as_slice() {
        [mode] if mode == "--dry-run" => true,
        [mode] if mode == "--enable" || mode == "--resume" => false,
        _ if setup_only || console::interactive() => {
            setup()?;
            true
        }
        _ => anyhow::bail!("usage: wakey-agent --setup | --dry-run | --enable | --resume"),
    };
    let json = fs::read_to_string("agent.json").context("read agent.json")?;
    let config = settings(&json)?;
    let key = parse_key(
        fs::read_to_string("control.key")
            .context("read control.key")?
            .trim(),
    )?;
    if args == ["--resume"] {
        // A changed profile between the panel check and bind must never go live.
        #[derive(serde::Deserialize)]
        struct Approval {
            agent: bool,
            approval: [u8; 32],
        }
        let saved: Approval = serde_json::from_slice(&fs::read("startup.json")?)?;
        anyhow::ensure!(
            saved.agent && saved.approval == wakey_agent::approval_stamp(&key, &json),
            "Changed agent settings require confirmation"
        );
    }
    if setup_only {
        return Ok(());
    }
    if console::interactive() {
        eprintln!("模拟模式，不执行电源操作。按 Ctrl+C 停止。");
    }
    let server = serve(config, key, simulate, |_| {});
    if !panel {
        return server.await;
    }
    // QProcess owns the only writer of this pipe. Even a crashed panel closes it.
    // Do not use Tokio's blocking pool here: it would wait for stdin on bind failure.
    let (done, closed) = tokio::sync::oneshot::channel();
    std::thread::Builder::new().spawn(move || {
        use std::io::Read;
        let _ = std::io::stdin().read_exact(&mut [0u8; 1]);
        let _ = done.send(());
    })?;
    tokio::select! {
        biased;
        _ = closed => Ok(()),
        result = server => result,
    }
}
