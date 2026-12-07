; Inno Setup script for the Windows installer. The workflow runs:
;   iscc /DAppVersion=0.3.2 /DStageDir=<folder> /DAppURL=<url> edit-coco.iss
; StageDir holds edit-coco.exe, the documents, the fonts and samples folders and
; assets\fonts\hotcoco (the same layout as the .zip package).

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "."
#endif
#ifndef AppURL
  #define AppURL ""
#endif

[Setup]
; Never change this: it is how a later version finds and replaces this one.
AppId={{74975CDA-0234-4790-9684-45E27B8D771E}
AppName=Edit CoCo
AppVersion={#AppVersion}
AppVerName=Edit CoCo {#AppVersion}
AppPublisher=Steve Norton
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\Edit CoCo
DefaultGroupName=Edit CoCo
UninstallDisplayIcon={app}\edit-coco.exe
SetupIconFile={#StageDir}\edit-coco.ico
LicenseFile={#StageDir}\LICENSE
OutputDir=.
OutputBaseFilename=edit-coco-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; Everyone's Program Files by default; the first page offers "only for me".
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
DisableProgramGroupPage=yes

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "{#StageDir}\edit-coco.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\edit-coco.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD_PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
; The fonts' licences, and the HotCoCo fonts the characters are drawn from
; (the program looks in assets\fonts\hotcoco beside itself).
Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion recursesubdirs
Source: "{#StageDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs
; Example files for the user to open.
Source: "{#StageDir}\samples\*"; DestDir: "{app}\samples"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Edit CoCo"; Filename: "{app}\edit-coco.exe"
Name: "{autoprograms}\Edit CoCo Samples"; Filename: "{app}\samples"
Name: "{autodesktop}\Edit CoCo"; Filename: "{app}\edit-coco.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\edit-coco.exe"; Description: "Start Edit CoCo"; Flags: nowait postinstall skipifsilent
