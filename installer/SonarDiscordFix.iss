; Inno Setup script for Sonar Discord Fix.
; Build:  ISCC.exe /DAppVersion=3.0.0 installer\SonarDiscordFix.iss   (or run build.ps1)
; The first page of the installer is a language picker (English / Português do Brasil);
; the choice is also pre-selected in the app's first-run setup.

#ifndef AppVersion
  #define AppVersion "3.0.0"
#endif
#define AppName "Sonar Discord Fix"
#define AppExe "SonarDiscordFix.exe"
#define Publisher "CodeXart Studio's"

[Setup]
AppId={{6B0B7C1E-3F0F-4C58-9D8E-5A7E2C1D9F41}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#Publisher}
AppPublisherURL=https://github.com/loponte/Steel-Series-Sonar-Discord-Echo-Fix-App
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; Per-user install: no administrator prompt.
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=SonarDiscordFix-Setup-{#AppVersion}
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\{#AppExe}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=yes
UsePreviousLanguage=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[CustomMessages]
english.LaunchApp=Open Sonar Discord Fix
brazilianportuguese.LaunchApp=Abrir o Sonar Discord Fix

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; The app manages this value itself ("Start with Windows"); declare it so uninstall removes it.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "SonarDiscordFix"; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent
; Self-update (the app runs this installer with /UPDATE=1): bring the tray service back.
Filename: "{app}\{#AppExe}"; Parameters: "--background"; Flags: nowait; Check: IsSelfUpdate

[Code]
function IsSelfUpdate(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

procedure StopRunningApp();
var
  ResultCode: Integer;
begin
  { Stops the tray service and any open window (also replaces the old Python build). }
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#AppExe}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function InitializeSetup(): Boolean;
begin
  Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningApp();
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Dir, Cfg, Lang: String;
begin
  { Seed the language chosen in this installer so the app's first-run setup pre-selects it. }
  if CurStep = ssPostInstall then
  begin
    Dir := ExpandConstant('{userappdata}\SonarDiscordFix');
    Cfg := Dir + '\config.json';
    if not FileExists(Cfg) then
    begin
      ForceDirectories(Dir);
      if ActiveLanguage = 'brazilianportuguese' then Lang := 'pt-BR' else Lang := 'en';
      SaveStringToFile(Cfg, '{"language":"' + Lang + '"}', False);
    end;
  end;
end;

function InitializeUninstall(): Boolean;
begin
  StopRunningApp();
  Result := True;
end;
