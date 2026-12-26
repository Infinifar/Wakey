//! HKCU only. An installed and a portable copy must not remove each other's login item.
use anyhow::Result;

#[cfg(windows)]
mod registry {
    use super::*;
    use std::{ffi::OsString, io::ErrorKind};
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "Wakey";

    fn command() -> Result<OsString> {
        let mut cmd = OsString::from("\"");
        cmd.push(std::env::current_exe()?);
        cmd.push("\"");
        Ok(cmd)
    }

    pub fn enabled() -> Result<bool> {
        let run = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN) {
            Ok(run) => run,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        match run.get_value::<OsString, _>(NAME) {
            Ok(value) => Ok(value.eq_ignore_ascii_case(&command()?)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set(enable: bool) -> Result<()> {
        if enabled()? == enable {
            return Ok(());
        }
        let (run, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
        if enable {
            let cmd = command()?;
            anyhow::ensure!(cmd.len() <= 260, "Move Wakey to a shorter path");
            run.set_value(NAME, &cmd)?;
        } else {
            run.delete_value(NAME)?;
        }
        Ok(())
    }
}
#[cfg(windows)]
pub use registry::{enabled, set};

#[cfg(not(windows))]
pub fn enabled() -> Result<bool> {
    Ok(false)
}

#[cfg(not(windows))]
pub fn set(_: bool) -> Result<()> {
    anyhow::bail!("Requires Windows")
}
