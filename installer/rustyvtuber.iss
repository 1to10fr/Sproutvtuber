; Inno Setup script for the Windows installer. Built by .github/workflows/build.yml.
#ifndef AppVersion
  #define AppVersion "0.9.0"
#endif

[Setup]
AppId={{42063BF9-8D71-4C12-885A-49C5CDF17B7F}
AppName=Rustyvtuber
AppVersion={#AppVersion}
AppPublisher=1to10fr
DefaultDirName={autopf}\Rustyvtuber
DefaultGroupName=Rustyvtuber
DisableProgramGroupPage=yes
; Installs for the current user by default, so no administrator prompt is needed.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=Rustyvtuber-Setup-{#AppVersion}
SetupIconFile=..\assets\icons\icon.ico
UninstallDisplayIcon={app}\rustyvtuber.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\target\release\rustyvtuber.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Rustyvtuber"; Filename: "{app}\rustyvtuber.exe"
Name: "{autoprograms}\Rustyvtuber (transparent avatar test)"; Filename: "{app}\rustyvtuber.exe"; Parameters: "--renderer wgpu-transparent"
Name: "{autoprograms}\Rustyvtuber (OpenGL mode)"; Filename: "{app}\rustyvtuber.exe"; Parameters: "--renderer glow"
Name: "{autodesktop}\Rustyvtuber"; Filename: "{app}\rustyvtuber.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\rustyvtuber.exe"; Description: "Launch Rustyvtuber"; Flags: nowait postinstall skipifsilent
