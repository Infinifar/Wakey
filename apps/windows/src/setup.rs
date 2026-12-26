//! Windows setup is a separate binary. Only this binary links the packaged Inno installer.
#![windows_subsystem = "windows"]
mod setup_art;
mod setup_page;
#[allow(dead_code)]
mod widgets;
mod window;

use setup_page::App;
use std::{env, ffi::OsString, io, path::PathBuf, process};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let preview = args.iter().any(|s| s == "--ui-smoke");
    if !preview && unattended(&args) {
        process::exit(invoke(&args).unwrap_or(1));
    }
    window::run(preview);
}

fn unattended(args: &[OsString]) -> bool {
    args.iter().any(|arg| {
        ["/silent", "/verysilent", "/?", "/help"]
            .iter()
            .any(|option| arg.eq_ignore_ascii_case(option))
    })
}

#[cfg(all(windows, not(test)))]
fn invoke(args: &[OsString]) -> io::Result<i32> {
    use std::{fs, io::Write};

    const PACKAGE: &[u8] = include_bytes!(env!(
        "WAKEY_INNO_PATH",
        "Run scripts/package-windows.ps1 to build setup"
    ));
    // Never reuse a predictable file or search PATH for the installer.
    let nonce =
        getrandom::u64().map_err(|_| io::Error::other("Temporary directory unavailable"))?;
    let dir = env::temp_dir().join(format!("wakey-{nonce:016x}"));
    fs::create_dir(&dir)?;
    let path = dir.join("setup.exe");
    let result = (|| {
        fs::File::create_new(&path)?.write_all(PACKAGE)?;
        let status = process::Command::new(&path).args(args).status()?;
        Ok(status.code().unwrap_or(1))
    })();
    let _ = fs::remove_file(path);
    let _ = fs::remove_dir(dir);
    result
}

#[cfg(any(not(windows), test))]
fn invoke(_: &[OsString]) -> io::Result<i32> {
    Err(io::ErrorKind::Unsupported.into())
}

struct Options {
    path: String,
    desktop: bool,
    login: bool,
    login_exists: bool,
}

impl Options {
    fn load(preview: bool) -> Self {
        let (location, login_exists) = if preview {
            (None, false)
        } else {
            previous_install()
        };
        let default = || {
            PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default())
                .join("Programs")
                .join("Wakey")
        };
        let path = if preview {
            r"C:\Users\Alex\AppData\Local\Programs\Wakey".to_owned()
        } else {
            location
                .unwrap_or_else(default)
                .to_string_lossy()
                .into_owned()
        };
        let mut options = Self {
            path,
            desktop: false,
            login: false,
            login_exists,
        };
        if !preview {
            for arg in env::args_os().skip(1) {
                if let Some(value) = arg.to_str() {
                    options.prefill(value);
                }
            }
        }
        options
    }

    // Interactive command line defaults remain visible and editable before installing.
    fn prefill(&mut self, arg: &str) {
        let Some((key, value)) = arg.split_once('=') else {
            return;
        };
        if key.eq_ignore_ascii_case("/dir") {
            self.path = value.to_owned();
        } else if key.eq_ignore_ascii_case("/tasks") {
            self.desktop = value
                .split(',')
                .any(|task| task.eq_ignore_ascii_case("desktop"));
            self.login = !self.login_exists
                && value
                    .split(',')
                    .any(|task| task.eq_ignore_ascii_case("login"));
        }
    }

    fn args(&self, lang: &str) -> Vec<OsString> {
        let tasks = [
            if self.desktop { "desktop" } else { "!desktop" },
            if self.login && !self.login_exists {
                "login"
            } else {
                "!login"
            },
        ];
        vec![
            "/VERYSILENT".into(),
            "/SUPPRESSMSGBOXES".into(),
            "/NORESTART".into(),
            "/SP-".into(),
            format!("/LANG={lang}").into(),
            format!("/DIR={}", self.path).into(),
            format!("/TASKS={}", tasks.join(",")).into(),
        ]
    }

    fn valid_path(&self) -> bool {
        let path = std::path::Path::new(&self.path);
        path.is_absolute()
            && path.parent().is_some()
            && !self
                .path
                .contains(['"', '\0', '\r', '\n', '*', '?', '<', '>', '|'])
            && !path
                .components()
                .any(|part| part == std::path::Component::ParentDir)
    }
}

#[cfg(windows)]
fn previous_install() -> (Option<PathBuf>, bool) {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let path = user
        .open_subkey(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.infinifar.Wakey_is1",
        )
        .and_then(|app| app.get_value::<OsString, _>("Inno Setup: App Path"))
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    let login = user
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .and_then(|key| key.get_raw_value("Wakey"))
        .is_ok();
    (path, login)
}

#[cfg(not(windows))]
fn previous_install() -> (Option<PathBuf>, bool) {
    (None, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_keep_unicode_and_do_not_enroll_existing_login() {
        let mut options = Options::load(true);
        options.prefill(r"/Dir=D:\Apps\安装 Wakey");
        let args = options.args("tw");
        assert!(unattended(&args));
        assert_eq!(args[4], "/LANG=tw");
        assert_eq!(args[5], r"/DIR=D:\Apps\安装 Wakey");
        assert_eq!(args[6], "/TASKS=!desktop,!login");
        options.prefill("/TASKS=desktop,login");
        assert_eq!(options.args("en")[6], "/TASKS=desktop,login");
        options.login_exists = true;
        assert_eq!(options.args("zh")[6], "/TASKS=desktop,!login");
        assert!(unattended(&["/VerySilent".into()]));
        assert!(!unattended(&["/LANG=zh".into()]));
        options.path = "../other".into();
        assert!(!options.valid_path());
    }
}
