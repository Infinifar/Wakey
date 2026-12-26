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
DisableWelcomePage=no
DisableDirPage=no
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
OutputDir={#Output}
OutputBaseFilename=Wakey-Windows-{#Arch}-Setup
SetupIconFile={#Icon}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dynamic
WizardSizePercent=115
WizardImageFile={#Media}\day.png
WizardImageFileDynamicDark={#Media}\night.png
WizardSmallImageFile=..\..\docs\images\launcher.png
ShowLanguageDialog=auto
UsePreviousTasks=no
RestartApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zh"; MessagesFile: "{#Media}\ChineseSimplified.isl"
Name: "tw"; MessagesFile: "{#Media}\ChineseTraditional.isl"

[Messages]
en.WelcomeLabel1=Welcome to Wakey
en.WelcomeLabel2=Wake computers on your network or let a paired phone control this PC.%n%nWakey Agent lets you choose which actions to allow, including lock, sleep, restart and shutdown. Wake Bridge sends wake packets to other computers.%n%nBoth services start off. Choose a private folder you can write to. Settings and keys stay beside Wakey.exe.
zh.WelcomeLabel1=欢迎使用 Wakey
zh.WelcomeLabel2=唤醒局域网里的电脑，也能让配对的手机控制这台电脑。%n%n本机控制  ·  Wakey Agent%n按需授权远程锁屏、睡眠、重启或关机。%n%n唤醒桥接  ·  Wake Bridge%n为同一网络内的其他电脑发送唤醒包。%n%n首次安装默认关闭两项服务。配置和密钥保存在程序旁，请选择个人可写的私有目录。
tw.WelcomeLabel1=歡迎使用 Wakey
tw.WelcomeLabel2=喚醒區域網路上的電腦，也能讓配對的手機控制這部電腦。%n%n本機控制  ·  Wakey Agent%n選擇允許的操作，包括鎖定、睡眠、重新啟動或關機。%n%n喚醒橋接  ·  Wake Bridge%n為同一網路內的其他電腦傳送喚醒封包。%n%n首次安裝預設關閉兩項服務。設定和金鑰保存在程式旁，請選擇個人可寫入的私人資料夾。
en.FinishedHeadingLabel=Wakey is ready
zh.FinishedHeadingLabel=Wakey 已安装
tw.FinishedHeadingLabel=Wakey 已安裝
en.FinishedLabel=Open Settings in Wakey to choose what starts at sign-in. Test pairing in simulation before allowing real actions.
zh.FinishedLabel=点击右上角的「设置」，选择登录时启动的服务。建议先用模拟模式测试手机配对，再授权真实操作。
tw.FinishedLabel=按右上角的「設定」，選擇登入時啟動的服務。建議先使用模擬模式測試手機配對，再授權實際操作。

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

[Run]
Filename: "{app}\Wakey.exe"; Description: "{cm:LaunchProgram,Wakey}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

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
