; Compile with scripts/package-windows.ps1. Requires Inno Setup 6.6.
[Setup]
AppId=io.github.infinifar.Wakey
AppName=Wakey
AppVersion={#Version}
AppPublisher=Infinifar
AppPublisherURL=https://github.com/Infinifar/Wakey
AppSupportURL=https://github.com/Infinifar/Wakey/issues
VersionInfoVersion={#Version}.0
VersionInfoDescription=Wakey Setup ({#Arch})
DefaultDirName={localappdata}\Programs\Wakey
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\Wakey.exe
UninstallDisplayName=Wakey ({#Arch})
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
MinVersion=10.0.22000
#else
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0
#endif
OutputDir={#Media}
OutputBaseFilename=engine
SetupIconFile={#Icon}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dynamic
UsePreviousTasks=no
RestartApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zh"; MessagesFile: "{#Media}\ChineseSimplified.isl"
Name: "tw"; MessagesFile: "{#Media}\ChineseTraditional.isl"

[CustomMessages]
en.Login=Open Wakey when I sign in to Windows
zh.Login=登录 Windows 时自动打开 Wakey
tw.Login=登入 Windows 時自動開啟 Wakey

[Tasks]
Name: "desktop"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "login"; Description: "{cm:Login}"; Flags: unchecked; Check: NoLoginItem

[Files]
Source: "{#Output}\Wakey-Windows-{#Arch}.exe"; DestDir: "{app}"; DestName: "Wakey.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Wakey"; Filename: "{app}\Wakey.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\Wakey"; Filename: "{app}\Wakey.exe"; WorkingDir: "{app}"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Wakey"; ValueData: """{app}\Wakey.exe"""; Tasks: login; Flags: createvalueifdoesntexist

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

function NoLoginItem: Boolean;
begin
  Result := not RegValueExists(HKCU, RunKey, 'Wakey');
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Cmd: String;
begin
  if Step = usUninstall then begin
    if RegQueryStringValue(HKCU, RunKey, 'Wakey', Cmd) and
       (CompareText(Cmd, ExpandConstant('"{app}\Wakey.exe"')) = 0) then
      RegDeleteValue(HKCU, RunKey, 'Wakey');
  end;
end;
