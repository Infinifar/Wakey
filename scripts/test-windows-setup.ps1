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
