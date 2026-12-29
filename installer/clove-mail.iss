; Installer of Clove Mail for Inno Setup. It installs for the current user only, so it
; needs no administrator rights. The release workflow builds it with
;   ISCC /DAppVersion=x.y.z installer\clove-mail.iss
; after `cargo build --release -p clove-app`.

#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=x.y.z installer\clove-mail.iss
#endif

[Setup]
; Never change the AppId, an update finds the installed program by it.
AppId={{9E3B6B5C-C610-48E5-BE4E-E7F5AF3CAF97}
AppName=Clove Mail
AppVersion={#AppVersion}
AppPublisher=kiranfin
DefaultDirName={autopf}\CloveMail
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\artifacts\release
OutputBaseFilename=CloveMail-{#AppVersion}-setup
SetupIconFile=..\crates\clove-app\assets\app-icon\clove-mail.ico
UninstallDisplayIcon={app}\CloveMail.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; As Windows speaks, without asking. The first language is the one for all others.
ShowLanguageDialog=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\clove-mail.exe"; DestDir: "{app}"; DestName: "CloveMail.exe"; Flags: ignoreversion

[Icons]
; The same AppUserModelID as in app.rs, otherwise the taskbar shows a pinned Clove Mail twice.
Name: "{autoprograms}\Clove Mail"; Filename: "{app}\CloveMail.exe"; AppUserModelID: "kiranfin.CloveMail"
Name: "{autodesktop}\Clove Mail"; Filename: "{app}\CloveMail.exe"; AppUserModelID: "kiranfin.CloveMail"; Tasks: desktopicon

[Registry]
; The app itself writes this key for its messages. Setup only takes it away again.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\kiranfin.CloveMail"; Flags: dontcreatekey uninsdeletekey

[Run]
Filename: "{app}\CloveMail.exe"; Description: "{cm:LaunchProgram,Clove Mail}"; Flags: nowait postinstall skipifsilent
