; Windows kurulumu. Yönetici izni istemez, yalnızca bu kullanıcıya kurar.
; Derleme: iscc /DSurum=0.1.0 paket\windows.iss   (önce cargo build --release)
#ifndef Surum
  #define Surum "0.0.0"
#endif

[Setup]
AppId={{6E0C2F0B-6C2D-4B0B-9C39-9E0B7B3F5C11}
AppName=Tüy
AppVersion={#Surum}
AppPublisher=ridvanc
AppPublisherURL=https://github.com/ridvanc/browser
DefaultDirName={autopf}\Tuy
DefaultGroupName=Tüy
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
SetupIconFile=..\assets\tuy.ico
UninstallDisplayIcon={app}\tuy.exe
OutputDir=..\build
OutputBaseFilename=Tuy-Kurulum-{#Surum}-x64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "masaustu"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "yol"; Description: "Komut satırından ""tuy"" diye açılabilsin (PATH'e ekle)"

[Files]
Source: "..\build\tuy.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Tüy"; Filename: "{app}\tuy.exe"
Name: "{autoprograms}\Tüy (gizli)"; Filename: "{app}\tuy.exe"; Parameters: "--gizli"
Name: "{autodesktop}\Tüy"; Filename: "{app}\tuy.exe"; Tasks: masaustu

[Registry]
; Varsayılan tarayıcı olarak seçilebilsin (Ayarlar > Uygulamalar > Varsayılan uygulamalar)
Root: HKCU; Subkey: "Software\Classes\TuyURL"; ValueType: string; ValueData: "Tüy"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\TuyURL"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\TuyURL\DefaultIcon"; ValueType: string; ValueData: "{app}\tuy.exe,0"
Root: HKCU; Subkey: "Software\Classes\TuyURL\shell\open\command"; ValueType: string; ValueData: """{app}\tuy.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy"; ValueType: string; ValueData: "Tüy"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\DefaultIcon"; ValueType: string; ValueData: "{app}\tuy.exe,0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\shell\open\command"; ValueType: string; ValueData: """{app}\tuy.exe"""
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Tüy"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Yazılımcılar için az RAM kullanan tarayıcı"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "TuyURL"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "TuyURL"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Tuy\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "TuyURL"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Tuy"; ValueData: "Software\Clients\StartMenuInternet\Tuy\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\tuy.exe"; Description: "{cm:LaunchProgram,Tüy}"; Flags: nowait postinstall skipifsilent

[Code]
const
  Ortam = 'Environment';

function YolVar(Yol: string): Boolean;
var
  Deger: string;
begin
  Result := RegQueryStringValue(HKCU, Ortam, 'Path', Deger) and (Pos(';' + Lowercase(Yol) + ';', ';' + Lowercase(Deger) + ';') > 0);
end;

procedure CurStepChanged(Adim: TSetupStep);
var
  Deger, Yol: string;
begin
  Yol := ExpandConstant('{app}');
  if (Adim = ssPostInstall) and WizardIsTaskSelected('yol') and not YolVar(Yol) then
  begin
    if not RegQueryStringValue(HKCU, Ortam, 'Path', Deger) then Deger := '';
    if (Deger <> '') and (Copy(Deger, Length(Deger), 1) <> ';') then Deger := Deger + ';';
    RegWriteExpandStringValue(HKCU, Ortam, 'Path', Deger + Yol);
  end;
end;

procedure CurUninstallStepChanged(Adim: TUninstallStep);
var
  Deger, Yol: string;
  Yer: Integer;
begin
  Yol := ExpandConstant('{app}');
  if (Adim = usPostUninstall) and RegQueryStringValue(HKCU, Ortam, 'Path', Deger) then
  begin
    Yer := Pos(';' + Lowercase(Yol) + ';', ';' + Lowercase(Deger) + ';');
    if Yer > 0 then
    begin
      Delete(Deger, Yer, Length(Yol) + 1);
      RegWriteExpandStringValue(HKCU, Ortam, 'Path', Deger);
    end;
  end;
end;
