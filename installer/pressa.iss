; Inno Setup script for Pressa. Built in CI by .github/workflows/release.yml:
;   ISCC /DMyAppVersion=0.1.0 /DSourceDir=dist installer\pressa.iss
; Per-user install: no administrator rights, files under %LOCALAPPDATA%\Programs\Pressa.

#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "dist"
#endif

#define MyAppName "Pressa"
#define MyAppExe "pressa.exe"

[Setup]
; Fixed forever: it is how Windows (and the next installer) recognises this app for upgrades and uninstall.
AppId={{60068E05-DA08-4D08-90A3-D51075A06D55}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher=echidistanti
AppPublisherURL=https://github.com/echidistanti/pressa
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
; Until 0.2.1 the app was Torchio: its Start menu folder gives way to one named Pressa. The program folder of an
; existing install stays where it is.
UsePreviousGroup=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExe}
SetupIconFile=..\crates\pressa\assets\icon.ico
UninstallDisplayName={#MyAppName}
OutputDir=output
OutputBaseFilename=pressa-{#MyAppVersion}-windows-x64-setup
Compression=lzma2/ultra
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"

[CustomMessages]
english.RemoveDataPrompt=Also remove Pressa's settings?%n%nYour comics are never touched.
italian.RemoveDataPrompt=Rimuovere anche le impostazioni di Pressa?%n%nI tuoi fumetti non vengono mai toccati.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\{#MyAppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\THIRDPARTY_LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\third_party\*"; DestDir: "{app}\third_party"; Flags: ignoreversion recursesubdirs

[InstallDelete]
; Left behind by the versions called Torchio.
Type: files; Name: "{app}\torchio.exe"
Type: filesandordirs; Name: "{autoprograms}\Torchio"
Type: files; Name: "{autodesktop}\Torchio.lnk"

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExe}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir, OldDir: String;
begin
  if CurUninstallStep <> usPostUninstall then Exit;
  DataDir := ExpandConstant('{userappdata}\pressa');
  { Where the versions called Torchio kept the settings. }
  OldDir := ExpandConstant('{userappdata}\torchio');
  if not DirExists(DataDir) and not DirExists(OldDir) then Exit;
  { A silent uninstall keeps the settings; an interactive one asks. }
  if UninstallSilent then Exit;
  if MsgBox(CustomMessage('RemoveDataPrompt'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
  begin
    DeleteFile(DataDir + '\settings.json');
    DeleteFile(OldDir + '\settings.json');
    { Removes the folders only when nothing else is left in them. }
    RemoveDir(DataDir);
    RemoveDir(OldDir);
  end;
end;
