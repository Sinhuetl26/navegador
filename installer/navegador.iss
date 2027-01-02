#ifndef AppVersion
  #define AppVersion "0.1.5"
#endif

[Setup]
AppId={{30DF56B6-98DF-4B63-BA15-A3CE04EF8501}
AppName=Navegador
AppVersion={#AppVersion}
AppPublisher=Sinhuetl26
AppPublisherURL=https://github.com/Sinhuetl26/navegador
AppSupportURL=https://github.com/Sinhuetl26/navegador/issues
AppUpdatesURL=https://github.com/Sinhuetl26/navegador/releases
DefaultDirName={autopf}\Navegador
DefaultGroupName=Navegador
UninstallDisplayIcon={app}\navegador.exe
SetupIconFile=..\assets\navegador.ico
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=Navegador-Setup-{#AppVersion}
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName=Navegador
VersionInfoCompany=Sinhuetl26

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"

[Files]
Source: "..\target\release\navegador.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\WebView2Bootstrapper.exe"; Flags: dontcopy

[Icons]
Name: "{group}\Navegador"; Filename: "{app}\navegador.exe"
Name: "{autodesktop}\Navegador"; Filename: "{app}\navegador.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\navegador.exe"; Description: "Abrir Navegador"; Flags: nowait runasoriginaluser

[Code]
const
  WebView2RuntimeKey = 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function RuntimeExistsInHive(RootKey: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(RootKey, WebView2RuntimeKey, 'pv', Version)
    and (Version <> '')
    and (Version <> '0.0.0.0');
end;

function IsWebView2Installed: Boolean;
begin
  Result := RuntimeExistsInHive(HKLM64)
    or RuntimeExistsInHive(HKLM32)
    or RuntimeExistsInHive(HKCU64)
    or RuntimeExistsInHive(HKCU32);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ExitCode: Integer;
begin
  Result := '';
  if IsWebView2Installed then
    exit;

  ExtractTemporaryFile('WebView2Bootstrapper.exe');
  if not Exec(ExpandConstant('{tmp}\WebView2Bootstrapper.exe'),
    '/silent /install', '', SW_HIDE, ewWaitUntilTerminated, ExitCode) then
  begin
    Result := 'No se pudo iniciar el instalador de Microsoft Edge WebView2 Runtime.';
    exit;
  end;

  if not IsWebView2Installed then
    Result := 'No se pudo instalar WebView2 Runtime. Reinicia Windows si se solicita e inténtalo de nuevo.';
end;
