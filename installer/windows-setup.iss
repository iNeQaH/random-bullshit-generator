#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

[Setup]
AppId={{8D6E4A7B-2C4B-4F6D-9B7A-1F3A5E7C9D01}
AppName=Random Bullshit Generator
AppVersion={#MyAppVersion}
AppPublisher=iNeQaH
DefaultDirName={localappdata}\Programs\RandomBullshitGenerator
DefaultGroupName=Random Bullshit Generator
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=random-bs-gen-v{#MyAppVersion}-windows-x86_64-setup
SetupIconFile=..\assets\poop.ico
UninstallDisplayIcon={app}\random-bs-gen.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\random-bs-gen.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Random Bullshit Generator"; Filename: "{app}\random-bs-gen.exe"
Name: "{group}\Uninstall Random Bullshit Generator"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Random Bullshit Generator"; Filename: "{app}\random-bs-gen.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\random-bs-gen.exe"; Description: "{cm:LaunchProgram,Random Bullshit Generator}"; Flags: nowait postinstall skipifsilent
