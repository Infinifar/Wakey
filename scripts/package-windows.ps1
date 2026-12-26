# Build one per-user installer on the matching Windows runner.
param(
    [Parameter(Mandatory)][ValidateSet('x64','arm64')][string]$Arch,
    [Parameter(Mandatory)][string]$Icon,
    [string]$Output = 'dist'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$Output = (Resolve-Path $Output).Path
$Icon = (Resolve-Path $Icon).Path
$root = Split-Path $PSScriptRoot
$work = Join-Path ([IO.Path]::GetTempPath()) ("wakey-setup-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
$version = (Select-String -Path "$root/apps/windows/Cargo.toml" -Pattern '^version = "(\d+\.\d+\.\d+)"$').Matches[0].Groups[1].Value
if (!$version) { throw "Missing desktop version" }

function Get-VerifiedFile($Url, $Name, $Sha) {
    $path = Join-Path $work $Name
    Invoke-WebRequest -Uri $Url -OutFile $path -MaximumRetryCount 3
    if ((Get-FileHash $path -Algorithm SHA256).Hash -ne $Sha) { throw "Digest mismatch for $Name" }
}
Get-VerifiedFile 'https://github.com/jrsoftware/issrc/releases/download/is-6_6_1/innosetup-6.6.1.exe' 'inno.exe' 'd243ce440c02705530699554fb9612b9b2bd7a2a90629cdb7f41e66f5faeb91f'
$lang = 'https://raw.githubusercontent.com/jrsoftware/issrc/is-6_6_1/Files/Languages/Unofficial'
Get-VerifiedFile "$lang/ChineseSimplified.isl" 'ChineseSimplified.isl' '7d544b9bb1d142cfa11f2e5d3cc8abe2e55f8e066c5124e3772675aa236e1278'
Get-VerifiedFile "$lang/ChineseTraditional.isl" 'ChineseTraditional.isl' 'ab22b0ebf82969d1c9a7208e0e9f60e5119c0c95b9dacc00eb8e5582c7d3c604'
$proc = Start-Process -FilePath "$work\inno.exe" -ArgumentList "/CURRENTUSER /VERYSILENT /NORESTART /SUPPRESSMSGBOXES /NOICONS /DIR=""$work\compiler""" -Wait -PassThru
if ($proc.ExitCode) { throw "Inno Setup bootstrap failed ($($proc.ExitCode))" }

# The Rust window is the only interactive wizard. Inno still owns the per-user
# installation, upgrades, silent command line, shortcuts and uninstaller.
$target = if ($Arch -eq 'arm64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
$manifest = "$root/apps/windows/Cargo.toml"
$targets = "$root/target"
$previous = $env:WAKEY_INNO_PATH
try {
    & "$work\compiler\ISCC.exe" "/DArch=$Arch" "/DOutput=$Output" "/DIcon=$Icon" "/DVersion=$version" "/DMedia=$work" "$root/deploy/desktop/Wakey.iss"
    if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
    $env:WAKEY_INNO_PATH = (Resolve-Path "$work\engine.exe").Path
    cargo +1.91.1 build --release --locked --manifest-path $manifest --target-dir $targets --target $target --features installer --bin wakey-setup
    if ($LASTEXITCODE -ne 0) { throw 'Setup UI compilation failed' }
    Copy-Item -LiteralPath "$targets/$target/release/wakey-setup.exe" -Destination "$Output/Wakey-Windows-$Arch-Setup.exe"
} finally {
    $env:WAKEY_INNO_PATH = $previous
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
