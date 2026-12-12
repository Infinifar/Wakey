//! No user-controlled program names, shell text or arguments.
use std::{
    io,
    process::{Command, Stdio},
};
use wakey_control::Action;

#[cfg(target_os = "linux")]
fn command(action: Action) -> Command {
    let (binary, arg) = match action {
        Action::Shutdown => ("/usr/bin/systemctl", "poweroff"),
        Action::Restart => ("/usr/bin/systemctl", "reboot"),
        Action::Sleep => ("/usr/bin/systemctl", "suspend"),
        Action::Lock => ("/usr/bin/loginctl", "lock-session"),
    };
    let mut cmd = Command::new(binary);
    cmd.arg(arg);
    if action != Action::Lock {
        cmd.args(["--no-block", "--no-ask-password"]);
    }
    cmd
}

#[cfg(target_os = "macos")]
fn command(action: Action) -> Command {
    let script = match action {
        Action::Shutdown => r#"tell application "System Events" to shut down"#,
        Action::Restart => r#"tell application "System Events" to restart"#,
        Action::Sleep => r#"tell application "System Events" to sleep"#,
        Action::Lock => {
            r#"tell application "System Events" to keystroke "q" using {control down, command down}"#
        }
    };
    let mut cmd = Command::new("/usr/bin/osascript");
    cmd.args(["-e", script]);
    cmd
}

#[cfg(target_os = "windows")]
fn command(action: Action) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let system = std::path::Path::new(&root).join("System32");
    if matches!(action, Action::Shutdown | Action::Restart) {
        let mut cmd = Command::new(system.join("shutdown.exe"));
        cmd.args([
            if action == Action::Shutdown {
                "/s"
            } else {
                "/r"
            },
            "/t",
            "0",
        ]);
        return cmd;
    }
    let mut cmd = Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"));
    let script = if action == Action::Lock {
        r#"$ErrorActionPreference='Stop'; Add-Type -Name Session -Namespace Wakey -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool LockWorkStation();'; if (-not [Wakey.Session]::LockWorkStation()) {exit 1}"#
    } else {
        r#"$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Windows.Forms; if (-not [System.Windows.Forms.Application]::SetSuspendState([System.Windows.Forms.PowerState]::Suspend, $false, $false)) {exit 1}"#
    };
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    cmd
}

pub fn execute(action: Action) -> io::Result<bool> {
    command(action)
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
}
