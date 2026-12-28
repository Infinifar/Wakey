//! First-run helpers shared by the two desktop binaries.
use anyhow::{Context, Result, ensure};
use std::{
    fs::OpenOptions,
    io::{self, Write},
    path::Path,
};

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
