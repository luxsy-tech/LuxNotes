; ---------------------------------------------------------------------------
; LuxNotes installer
;
; Build (needs Inno Setup 6, https://jrsoftware.org/isinfo.php):
;
;   ISCC installer\setup.iss
;
; Output: dist\LuxNotes_Setup_<version>.exe
; ---------------------------------------------------------------------------

#define AppName     "LuxNotes"
#define AppVersion  "1.4.0"
#define AppPublisher "LuxNotes"
#define AppExe      "luxnotes.exe"
#define AppId       "A6FB7BB9-8FA2-4EB8-8654-A39350653D3A"

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppVerName={#AppName} {#AppVersion}
; Per-machine install under Program Files; the app itself keeps its settings
; per user in %APPDATA%\LuxNotes.
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExe}
OutputDir=..\dist
OutputBaseFilename=LuxNotes_Setup_{#AppVersion}
SetupIconFile=..\assets\icon.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
PrivilegesRequired=admin
; Tells Explorer that file associations changed.
ChangesAssociations=yes
; The release is built as x86_64.
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; No "are you sure" prompt when removing: the uninstaller already asks.
DisableProgramGroupPage=yes

[Languages]
Name: "german";  MessagesFile: "compiler:Languages\German.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
german.TaskDesktop=Desktop-VerknÃ¼pfung erstellen
german.GroupAssociate=Dateizuordnung
german.GroupDocs=Dokumentation
german.Launch=LuxNotes starten
english.TaskDesktop=Create a desktop shortcut
english.GroupAssociate=File associations
english.GroupDocs=Documentation
english.Launch=Launch LuxNotes
spanish.TaskDesktop=Crear un acceso directo en el escritorio
spanish.GroupAssociate=Asociaciones de archivos
spanish.GroupDocs=DocumentaciÃ³n
spanish.Launch=Iniciar LuxNotes

[Tasks]
Name: "desktopicon"; Description: "{cm:TaskDesktop}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "associate";   Description: "Markdown (*.md, *.markdown)"; GroupDescription: "{cm:GroupAssociate}"; Flags: checkedonce

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md";   DestDir: "{app}"; Flags: ignoreversion
Source: "..\SECURITY.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{group}\{cm:GroupDocs}\README";   Filename: "{app}\README.md"
Name: "{group}\{cm:GroupDocs}\Security"; Filename: "{app}\SECURITY.md"
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; ProgID, reused by every associated extension below.
Root: HKA; Subkey: "Software\Classes\LuxNotes.Markdown"; ValueType: string; ValueData: "Markdown"; Flags: uninsdeletekey; Tasks: associate
Root: HKA; Subkey: "Software\Classes\LuxNotes.Markdown\DefaultIcon"; ValueType: string; ValueData: "{app}\{#AppExe},0"; Tasks: associate
Root: HKA; Subkey: "Software\Classes\LuxNotes.Markdown\shell\open\command"; ValueType: string; ValueData: """{app}\{#AppExe}"" ""%1"""; Tasks: associate

; Extensions. `uninsdeletevalue` leaves the key in place when another program
; has claimed it after us, so uninstalling LuxNotes does not break that.
Root: HKA; Subkey: "Software\Classes\.md"; ValueType: string; ValueData: "LuxNotes.Markdown"; Flags: uninsdeletevalue; Tasks: associate
Root: HKA; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueData: "LuxNotes.Markdown"; Flags: uninsdeletevalue; Tasks: associate
Root: HKA; Subkey: "Software\Classes\.mdown"; ValueType: string; ValueData: "LuxNotes.Markdown"; Flags: uninsdeletevalue; Tasks: associate

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent

[Code]
const
  ExtPrefix = 'Software\Classes\';
  UcPrefix  = 'Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\';

// Windows keeps per-extension state under FileExts that outranks every
// registry mapping: the user's default choice (UserChoice) plus the
// "Open with" history. A stale entry there makes double-click ignore the
// mapping above entirely — the shell either asks "choose an app" or does
// nothing at all. Drop the whole entry so the mapping written above is what
// the shell actually resolves; Windows rebuilds the key on first use.
// The key is ACL-protected on some systems; if the reset fails the mapping
// still shows up in "Open with" and in "Choose default apps".
procedure ResetUserDefault(const Ext: String);
begin
  RegWriteStringValue(HKCU, ExtPrefix + Ext, '', 'LuxNotes.Markdown');
  RegDeleteKeyIncludingSubkeys(HKCU, UcPrefix + Ext);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    if WizardIsTaskSelected('associate') then begin
      ResetUserDefault('.md');
      ResetUserDefault('.markdown');
      ResetUserDefault('.mdown');
    end;
  end;
end;
