; PROJECT LEONI v4.0.0 - Inno Setup 6 Installer Script
; Build default (Clean Public) installer:
;   ISCC.exe installer\leoni-setup.iss
;
; Optional overrides:
;   /DLauncherExe="path\to\LEONI.exe"
;   /DAppTitle="PROJECT LEONI"
;   /DOutputBaseName="PROJECT-LEONI-v4.0.0-Setup"
;   /DOutputDir="path\to\output"

#ifndef AppVersion
  #define AppVersion "4.0.0"
#endif

#ifndef AppTitle
  #define AppTitle "PROJECT LEONI"
#endif

#ifndef LauncherExe
  #define LauncherExe "..\LEONI.exe"
#endif

#ifndef OutputBaseName
  #define OutputBaseName "PROJECT-LEONI-v4.0.0-Setup"
#endif

#ifndef OutputDir
  #define OutputDir "output"
#endif

#ifndef AppIdGuid
  #define AppIdGuid "{{8C6E4D2A-9F1B-4E7A-B532-2D8F9A1C2026}"
#endif

[Setup]
AppId={#AppIdGuid}
AppName={#AppTitle}
AppVersion={#AppVersion}
AppVerName={#AppTitle} v{#AppVersion}
AppPublisher=PROJECT LEONI
DefaultDirName={localappdata}\Programs\PROJECT LEONI
DefaultGroupName={#AppTitle}
AllowNoIcons=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE.txt
SetupIconFile=..\assets\leoni-logo.ico
UninstallDisplayIcon={app}\LEONI.exe
UninstallDisplayName={#AppTitle} v{#AppVersion}
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseName}
Compression=lzma2/normal
LZMANumBlockThreads=8
SolidCompression=yes
#if VER >= 0x06060000
WizardStyle=modern dynamic
#else
WizardStyle=modern
#endif
CloseApplications=yes
RestartApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Dirs]
Name: "{app}\mods"

[Files]
Source: "{#LauncherExe}"; DestDir: "{app}"; DestName: "LEONI.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\fix_tdr_60s.reg"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\leoni-config.example.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\*"; DestDir: "{app}\assets"; Excludes: "*.bak,*.tmp,*.log"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\bin\*"; DestDir: "{app}\bin"; Excludes: "*.log,*.pdb,*.bak,*.tmp,leoni-nvidia.exe,shader-replace-nvidia\*"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\anr\*"; DestDir: "{app}\anr"; Excludes: "*.log,*.dmp,*.bak,*.tmp"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#AppTitle}"; Filename: "{app}\LEONI.exe"; WorkingDir: "{app}"; IconFilename: "{app}\assets\leoni-logo.ico"
Name: "{autodesktop}\{#AppTitle}"; Filename: "{app}\LEONI.exe"; WorkingDir: "{app}"; IconFilename: "{app}\assets\leoni-logo.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\LEONI.exe"; Description: "Launch {#AppTitle} v{#AppVersion}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\anr\*.log"
Type: files; Name: "{app}\anr\*.dmp"
