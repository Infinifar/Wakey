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

# Scalable wizard artwork. Keep the native controls, keyboard navigation and DPI handling.
Add-Type -AssemblyName System.Drawing
function New-WizardPanel($Name, $Base, $Ripple, $Accent, $Ink) {
    $canvas = [Drawing.Bitmap]::new(656,1256)
    $g = [Drawing.Graphics]::FromImage($canvas)
    $g.SmoothingMode = 'AntiAlias'
    $g.InterpolationMode = 'HighQualityBicubic'
    $g.TextRenderingHint = 'AntiAliasGridFit'
    $g.ScaleTransform(4,4)
    $g.Clear([Drawing.ColorTranslator]::FromHtml($Base))
    $pen = [Drawing.Pen]::new([Drawing.ColorTranslator]::FromHtml($Ripple),1.25)
    $dot = [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($Accent))
    $text = [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($Ink))
    $font = [Drawing.Font]::new("Segoe UI",21,[Drawing.FontStyle]::Bold,[Drawing.GraphicsUnit]::Pixel)
    $logo = [Drawing.Image]::FromFile("$root/docs/images/launcher.png")
    try {
        foreach ($r in 49,67,106,127,150,174) {
            $g.DrawEllipse($pen,(82-$r),(120-$r),(2*$r),(2*$r))
        }
        $g.FillEllipse($dot,115,36,8,8)
        $g.FillEllipse($dot,19,93,5,5)
        $g.FillEllipse($dot,131,158,7,7)
        $g.FillEllipse($dot,15,253,6,6)
        $g.DrawImage($logo,46,84,72,72)
        $size = $g.MeasureString('Wakey',$font)
        $g.DrawString('Wakey',$font,$text,[single](82-$size.Width/2),[single]188)
        $canvas.Save("$work\$Name.png",[Drawing.Imaging.ImageFormat]::Png)
    } finally {
        foreach ($obj in $logo,$font,$text,$dot,$pen,$g,$canvas) { $obj.Dispose() }
    }
}
New-WizardPanel day '#E8EEFF' '#CBDAFF' '#3964D8' '#142D67'
New-WizardPanel night '#131C33' '#24355D' '#8DB1FF' '#DBE6FF'
& "$work\compiler\ISCC.exe" "/DArch=$Arch" "/DOutput=$Output" "/DIcon=$Icon" "/DVersion=$version" "/DMedia=$work" "$root/deploy/desktop/Wakey.iss"
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
