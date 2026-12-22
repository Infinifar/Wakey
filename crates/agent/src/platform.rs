//! No user-controlled program names, shell text or arguments.
use std::{
    io,
    process::{Command, Stdio},
};
use wakey_control::Action;

#[cfg(target_os = "linux")]
fn command(action: Action) -> Command {
    let shell =
        if action == Action::Lock && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
            let mut locations = vec![
                std::path::PathBuf::from("/usr/bin/omarchy-shell"),
                std::path::PathBuf::from("/usr/share/omarchy/bin/omarchy-shell"),
            ];
            if let Some(home) = std::env::home_dir() {
                locations.push(home.join(".local/share/omarchy/bin/omarchy-shell"));
            }
            locations.into_iter().find(|path| path.is_file())
        } else {
            None
        };
    linux_command(action, shell.as_deref())
}

#[cfg(target_os = "linux")]
fn linux_command(action: Action, omarchy: Option<&std::path::Path>) -> Command {
    // Same lock IPC used by Omarchy 4.6's omarchy-system-lock.
    if let (Action::Lock, Some(shell)) = (action, omarchy) {
        let mut cmd = Command::new(shell);
        cmd.args(["lock", "lock"]);
        return cmd;
    }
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
    let mut cmd = command(action);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd.stdin(Stdio::null()).status().map(|s| s.success())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn lock_uses_omarchy_ipc_or_logind_without_running_either() {
        let shell = std::path::Path::new("/usr/bin/omarchy-shell");
        let native = linux_command(Action::Lock, Some(shell));
        assert_eq!(native.get_program(), shell);
        assert_eq!(native.get_args().collect::<Vec<_>>(), ["lock", "lock"]);
        let generic = linux_command(Action::Lock, None);
        assert_eq!(generic.get_program(), "/usr/bin/loginctl");
        let sleep = linux_command(Action::Sleep, Some(shell));
        assert_eq!(sleep.get_program(), "/usr/bin/systemctl");
    }
}
