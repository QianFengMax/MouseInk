; MouseInk 安装包脚本（Inno Setup 6.3+，支持 arm64）
; 本安装包【不包含】运行库，缺运行库时会提示并给出官方下载链接。
; 由 CI 传入定义：MyAppVersion / MyArch / MySourceDir / MyOutputDir

#define MyAppName "MouseInk"
#define MyAppPublisher "QianFengMax"
#define MyAppExeName "MouseInk.App.exe"
#define MyAppId "{{B7A3F1C4-9E2D-4A6B-8C15-3F7D9E0A2B48}"

#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif
#ifndef MyArch
  #define MyArch "x64"
#endif
#ifndef MySourceDir
  #define MySourceDir "..\Dist"
#endif
#ifndef MyOutputDir
  #define MyOutputDir "..\DistSetup"
#endif

; 官方下载页（缺运行库时提示用户自行安装）
#define DotNetUrl "https://dotnet.microsoft.com/download/dotnet/11.0"
#define WinAppSdkUrl "https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads"

[Setup]
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL=https://github.com/QianFengMax/MouseInk
AppSupportURL=https://github.com/QianFengMax/MouseInk/issues
AppUpdatesURL=https://github.com/QianFengMax/MouseInk/releases

; 默认安装到 Program Files（所有用户）
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes

; 需要管理员权限（写入 Program Files）
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=

; 架构限制：x64 版只允许真正的 x64 系统，arm64 版只允许 arm64 系统
#if MyArch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64compatible
#endif

OutputDir={#MyOutputDir}
OutputBaseFilename=MouseInk-{#MyArch}-Setup
SetupIconFile=..\app\MouseInk.App\Assets\AppIcon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}

Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=no
DisableWelcomePage=no
CloseApplications=yes
RestartApplications=no
AllowUNCPath=no
MinVersion=10.0.17763

[Languages]
Name: "chs"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "附加任务："; Flags: unchecked

[Files]
Source: "{#MySourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
; 升级时清掉旧文件，避免残留旧版本 dll/xbf
Type: filesandordirs; Name: "{app}\*"

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{group}\卸载 {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Description: "运行 {#MyAppName}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\core.log"
Type: files; Name: "{app}\startup.log"

[Code]
const
  DotNetUrl = '{#DotNetUrl}';
  WinAppSdkUrl = '{#WinAppSdkUrl}';

{ 是否找到匹配的目录（用于检测运行库） }
function DirExistsPattern(const Pattern: String): Boolean;
var
  FindRec: TFindRec;
begin
  Result := False;
  if FindFirst(Pattern, FindRec) then
  begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0 then
        begin
          Result := True;
          Break;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

{ .NET 11 桌面运行时 }
function HasDotNet11Desktop: Boolean;
begin
  Result := DirExistsPattern(ExpandConstant('{commonpf}\dotnet\shared\Microsoft.WindowsDesktop.App\11.*'));
end;

{ Windows App Runtime 2.7（WinUI3 依赖）}
function HasWinAppRuntime27: Boolean;
begin
  Result := DirExistsPattern(ExpandConstant('{commonpf}\WindowsApps\Microsoft.WindowsAppRuntime.2_2.7.*'));
end;

function OpenUrl(const Url: String): Boolean;
var
  ErrCode: Integer;
begin
  Result := ShellExec('open', Url, '', '', SW_SHOWNORMAL, ewNoWait, ErrCode);
end;

{ 安装前关闭正在运行的 MouseInk }
procedure StopRunningApp;
var
  ResultCode: Integer;
begin
  Exec('taskkill.exe', '/F /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningApp;
  Result := '';
end;

function InitializeSetup: Boolean;
var
  MissDotNet, MissWinAppSdk: Boolean;
  Msg: String;
  Answer: Integer;
begin
  Result := True;
  MissDotNet := not HasDotNet11Desktop;
  MissWinAppSdk := not HasWinAppRuntime27;
  if (not MissDotNet) and (not MissWinAppSdk) then
    exit;

  Msg := '本程序需要以下运行库，但当前系统未检测到：' + #13#10 + #13#10;
  if MissDotNet then
    Msg := Msg + '  • .NET 11 桌面运行时（Microsoft.WindowsDesktop.App 11.x）' + #13#10;
  if MissWinAppSdk then
    Msg := Msg + '  • Windows App Runtime 2.7（WinUI 3 依赖）' + #13#10;
  Msg := Msg + #13#10 + '本安装包不包含运行库，需要先自行安装。' + #13#10 + #13#10 +
         '点「是」：现在打开下载页面（推荐，装好后再运行本安装包）' + #13#10 +
         '点「否」：仍然继续安装（程序可能无法启动）';

  Answer := MsgBox(Msg, mbConfirmation, MB_YESNO);
  if Answer = IDYES then
  begin
    if MissDotNet then
      OpenUrl(DotNetUrl);
    if MissWinAppSdk then
      OpenUrl(WinAppSdkUrl);
    Result := False; { 退出安装，让用户先装运行库 }
  end
  else
    Result := True; { 用户坚持继续 }
end;
