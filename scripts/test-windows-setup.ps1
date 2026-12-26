# Only on a disposable Windows CI runner. Do not change a developer's installation.
param([Parameter(Mandatory)][ValidateSet('x64','arm64')][string]$Arch)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:WAKEY_RUNNER -ne 'github-hosted') {
    throw 'Use a GitHub-hosted Windows runner'
}
$install = Join-Path $env:RUNNER_TEMP 'Wakey test 安装'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Get-Login {
    (Get-ItemProperty -Path $run -Name Wakey -ErrorAction SilentlyContinue).Wakey
}
function Invoke-Wizard($Path, $Options) {
    $proc = Start-Process -FilePath $Path -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $Options" -Wait -PassThru
    if ($proc.ExitCode) { throw "Installer returned $($proc.ExitCode)" }
}
if ((Test-Path $install) -or (Get-Login)) { throw "Runner already has Wakey" }
$setup = "$PWD\dist\Wakey-Windows-$Arch-Setup.exe"
$portable = "$PWD\dist\Wakey-Windows-$Arch.exe"
# Capture only this installer’s welcome window, never the runner desktop.
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WizardPreview {
    [StructLayout(LayoutKind.Sequential)]
    public struct Bounds { public int left, top, right, bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Bounds b);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
}
'@
$wizard = Start-Process -FilePath $setup -ArgumentList '/SP- /LANG=zh' -PassThru
try {
    for ($i=0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 250
        $child = Get-Process -Name "Wakey-Windows-$Arch-Setup*" -ErrorAction SilentlyContinue |
            Where-Object { $_.MainWindowHandle -and $_.MainWindowTitle -like '*Wakey*' } | Select-Object -First 1
        if (!$child) { continue }
        Start-Sleep -Milliseconds 800
        $bounds = New-Object WizardPreview+Bounds
        $hwnd = $child.MainWindowHandle
        if (![WizardPreview]::GetWindowRect($hwnd,[ref]$bounds)) { continue }
        $width = $bounds.right - $bounds.left
        $height = $bounds.bottom - $bounds.top
        if ($width -lt 420 -or $height -lt 300) { continue }
        $bitmap = [Drawing.Bitmap]::new($width,$height)
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        $dc = $graphics.GetHdc()
        try { $ok = [WizardPreview]::PrintWindow($hwnd,$dc,2) }
        finally { $graphics.ReleaseHdc($dc); $graphics.Dispose() }
        if ($ok) { $bitmap.Save("$PWD\wakey-setup.png",[Drawing.Imaging.ImageFormat]::Png) }
        $bitmap.Dispose()
        break
    }
} catch { Write-Warning "Welcome preview unavailable: $_" }
finally {
    if (!$wizard.HasExited) { $wizard.Kill($true); $wizard.WaitForExit() }
}
Invoke-Wizard $setup "/LANG=zh /DIR=""$install"" /TASKS=""login"""
if ((Get-FileHash "$install\Wakey.exe").Hash -ne (Get-FileHash $portable).Hash) { throw 'Installed binary mismatch' }
if ((Get-Login) -ne """$install\Wakey.exe""") { throw 'Login item missing' }
if (Test-Path "$install\control.key") { throw 'Unexpected agent setup' }
Set-Content "$install\agent.json" 'preserve-me'
Invoke-Wizard $setup "/LANG=en /DIR=""$install"""
if ((Get-Login) -ne """$install\Wakey.exe""") { throw 'Login item lost on upgrade' }
Invoke-Wizard "$install\unins000.exe" ''
if ((Get-Login) -or (Test-Path "$install\Wakey.exe")) { throw 'Uninstall did not remove owned files' }
if ((Get-Content "$install\agent.json") -ne 'preserve-me') { throw 'Configuration lost' }
