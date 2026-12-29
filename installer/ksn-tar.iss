#define Product "ksn-tar"
#define Exe "ksn-tar.exe"
#define Repo "https://github.com/Ksnnivy333/KSN-TAR"
#ifndef AppVersion
  #error AppVersion is required
#endif

[Setup]
AppId=ksn-tar
AppName={#Product}
AppVersion={#AppVersion}
AppPublisher=Ksnnivy333
AppPublisherURL={#Repo}
AppSupportURL={#Repo}/issues
AppUpdatesURL={#Repo}/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoDescription=ksn-tar Setup
DefaultDirName={localappdata}\Programs\ksn-tar
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableWelcomePage=no
DisableReadyPage=no
UninstallDisplayName={#Product}
UninstallDisplayIcon={app}\{#Exe}
SetupIconFile=ksn-tar.ico
#ifdef KsnSigned
SignTool=ksnsign
SignedUninstaller=yes
#endif
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=..
OutputBaseFilename=ksn-tar-Setup-x64
CloseApplications=no
RestartApplications=no
AllowCancelDuringInstall=no
UsePreviousLanguage=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
es.SystemDetected=Sistema detectado: %1 (compilación %2).
en.SystemDetected=Detected system: %1 (build %2).
es.WallpaperMode=El efecto de cristal usará el fondo de escritorio desenfocado.
en.WallpaperMode=The glass effect will use the blurred desktop wallpaper.
es.TryMode=ksn-tar (probar junto a la barra de Windows)
en.TryMode=ksn-tar (try alongside the Windows taskbar)
es.Recover=Restaurar la barra de Windows
en.Recover=Restore the Windows taskbar
es.StopFailed=Cierra ksn-tar desde Ajustes y vuelve a intentarlo.
en.StopFailed=Quit ksn-tar from Settings and try again.
es.Launch=Abrir ksn-tar
en.Launch=Launch ksn-tar

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\ksn-tar.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\Bloquear-red.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\Restaurar-barra.cmd"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\ksn-tar\ksn-tar"; Filename: "{app}\{#Exe}"; WorkingDir: "{app}"
Name: "{userprograms}\ksn-tar\{cm:TryMode}"; Filename: "{app}\{#Exe}"; Parameters: "--try"; WorkingDir: "{app}"
Name: "{userprograms}\ksn-tar\{cm:Recover}"; Filename: "{app}\{#Exe}"; Parameters: "--restore"; WorkingDir: "{app}"
Name: "{userdesktop}\ksn-tar"; Filename: "{app}\{#Exe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#Exe}"; Description: "{cm:Launch}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\ksn-tar.exe.previous"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  RunValue = 'SmoothLocal';

function SystemSummary(Build: Cardinal): String;
var
  Name: String;
begin
  if Build >= 22000 then
    Name := 'Windows 11'
  else
    Name := 'Windows 10';
  Result := FmtMessage(CustomMessage('SystemDetected'), [Name, IntToStr(Build)]);
  if Build < 22000 then
    Result := Result + #13#10 + CustomMessage('WallpaperMode');
end;

procedure InitializeWizard;
var
  Version: TWindowsVersion;
  Summary: String;
begin
  GetWindowsVersionEx(Version);
  Summary := SystemSummary(Version.Build);
  Log(Summary);
  WizardForm.WelcomeLabel2.Caption := WizardForm.WelcomeLabel2.Caption + #13#10#13#10 + Summary;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  ExtractTemporaryFile('ksn-tar.exe');
  if not Exec(ExpandConstant('{tmp}\ksn-tar.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then
    Result := CustomMessage('StopFailed');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Entry, Base: String;
begin
  if (CurStep = ssPostInstall) and RegQueryStringValue(HKCU, RunKey, RunValue, Entry) then begin
    Base := ExtractFileName(RemoveQuotes(Entry));
    if (CompareText(Base, 'ksn-tar.exe') = 0) or (CompareText(Base, 'SmoothLocal.exe') = 0) then
      RegWriteStringValue(HKCU, RunKey, RunValue, ExpandConstant('"{app}\ksn-tar.exe"'));
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Entry, Target: String;
  Code: Integer;
begin
  if CurUninstallStep = usUninstall then begin
    Target := ExpandConstant('{app}\ksn-tar.exe');
    if FileExists(Target) then
      Exec(Target, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    if RegQueryStringValue(HKCU, RunKey, RunValue, Entry) and (CompareText(RemoveQuotes(Entry), Target) = 0) then
      RegDeleteValue(HKCU, RunKey, RunValue);
  end;
end;
