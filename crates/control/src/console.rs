//! First-run helpers shared by the two desktop binaries.
use anyhow::{Context, Result, ensure};
use std::{
    fs::OpenOptions,
    io::{self, IsTerminal, Write},
    path::Path,
};

pub fn interactive() -> bool {
    cfg!(windows)
        && std::env::args_os().len() == 1
        && io::stdin().is_terminal()
        && io::stderr().is_terminal()
}

pub fn prompt(question: &str, default: &str) -> Result<String> {
    eprint!("{question} [{default}] > ");
    io::stderr().flush()?;
    let mut line = String::new();
    ensure!(io::stdin().read_line(&mut line)? > 0, "input closed");
    if line.trim().is_empty() {
        Ok(default.to_owned())
    } else {
        Ok(line.trim().to_owned())
    }
}

pub fn save_new(path: &str, contents: &str) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("create {path}"))?;
    writeln!(file, "{contents}")?;
    eprintln!("已创建 {path}");
    Ok(())
}

pub fn ensure_secret(path: &str) -> Result<()> {
    if !Path::new(path).try_exists()? {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|err| anyhow::anyhow!("{err}"))?;
        let secret: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        save_new(path, &secret)?;
    }
    eprintln!("手机配对时请在本机查看 {path}，请勿分享或上传。");
    Ok(())
}

pub fn finish(result: Result<()>) -> Result<()> {
    if interactive()
        && let Err(error) = &result
    {
        eprintln!("\nWakey 启动失败\n{error:#}");
        let _ = prompt("请检查当前目录的配置、IP 和端口。按回车退出", "");
    }
    result
}
