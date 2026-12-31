[Setup]
AppId=LowKey.BassPractice
AppName=LowKey
AppVersion={#Version}
AppPublisher=LowKey
AppPublisherURL=https://github.com/viperx77/LowKey
AppUpdatesURL=https://github.com/viperx77/LowKey/releases
DefaultDirName={localappdata}\Programs\LowKey
DefaultGroupName=LowKey
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\LowKey.ico
UninstallDisplayIcon={app}\LowKey.exe
OutputDir={#Dest}
OutputBaseFilename=LowKey-{#Tag}-setup-x64
WizardStyle=modern
Compression=lzma2/fast
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
#ifdef Signing
SignTool=lowkey
SignedUninstaller=yes
#endif

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

Source: "{#Dest}\addon\gpu\*"; DestDir: "{app}\gpu"; Flags: ignoreversion recursesubdirs createallsubdirs; Check: IncludeGPU

[Icons]
Name: "{group}\LowKey"; Filename: "{app}\LowKey.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\LowKey"; Filename: "{app}\LowKey.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\LowKey.exe"; WorkingDir: "{app}"; Description: "Launch LowKey"; Flags: nowait postinstall skipifsilent

[Code]
function IncludeGPU: Boolean;
begin
  Result := FileExists(ExpandConstant('{sys}\nvcuda.dll')) or
            FileExists(ExpandConstant('{app}\gpu\lowkey-cuda.exe'));
end;

function RuntimePresent: Boolean;
begin
  Result := FileExists(ExpandConstant('{sys}\vcruntime140.dll')) and
            FileExists(ExpandConstant('{sys}\vcruntime140_1.dll')) and
            FileExists(ExpandConstant('{sys}\msvcp140.dll'));
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo,
  MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := MemoDirInfo + NewLine + NewLine + 'Component check' + NewLine +
    Space + 'Included: CPU model and DirectML' + NewLine;
  if RuntimePresent then
    Result := Result + Space + 'Microsoft Visual C++ x64 runtime found' + NewLine
  else
    Result := Result + Space + 'Required: Microsoft Visual C++ x64 runtime' + NewLine;
  if IncludeGPU then
    Result := Result + Space + 'GPU add-on included. CUDA 12 and cuDNN 8 are required for GPU use.' + NewLine
  else
    Result := Result + Space + 'No NVIDIA driver detected. CPU processing is available.' + NewLine;
  if not FileExists(ExpandConstant('{sys}\curl.exe')) then
    Result := Result + Space + 'Windows curl missing. Album search unavailable.' + NewLine;
  if not FileExists(ExpandConstant('{app}\vgm\vgmstream-cli.exe')) then
    Result := Result + Space + 'Optional Rocksmith audio decoder not detected.' + NewLine;
  Result := Result + NewLine + MemoTasksInfo;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ErrorCode: Integer;
begin
  Result := '';
  if RuntimePresent then exit;
  Result := 'Install the Microsoft Visual C++ x64 runtime and retry setup. https://aka.ms/vs/17/release/vc_redist.x64.exe';
  if not WizardSilent then
    if MsgBox(Result + #13#10 + 'Open the Microsoft download now?', mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', 'https://aka.ms/vs/17/release/vc_redist.x64.exe', '', '', SW_SHOWNORMAL, ewNoWait, ErrorCode);
end;
