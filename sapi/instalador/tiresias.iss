; Instalador de las voces de Tiresias para SAPI 5 (Windows de 64 bits).
; Se compila con Inno Setup 6: ISCC.exe /DVersion=1.3.7 sapi\instalador\tiresias.iss
; Espera en dist\sapi lo que deja «compilar.bat sapi».
#ifndef Version
  #error Falta la versión: use /DVersion=X.Y.Z
#endif

[Setup]
AppId={{5E0E8E5B-2F0E-4B43-9E0B-0E6B6A3B7D11}
AppName=Tiresias TTS SAPI 5
AppVersion={#Version}
AppVerName=Tiresias TTS SAPI 5 {#Version}
AppPublisher=Héctor J. Benítez Corredera
AppPublisherURL=https://github.com/hxebolax/TiresiasTTS
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Tiresias TTS
DisableDirPage=yes
DefaultGroupName=Tiresias TTS
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\..\dist
OutputBaseFilename=TiresiasTTS-{#Version}-SAPI5
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=Tiresias TTS SAPI 5
UninstallDisplayIcon={app}\TiresiasVoces.exe
; Un lector de pantalla puede estar hablando con estas voces: nunca se cierra. Si
; la DLL está en uso, se sustituye al reiniciar.
CloseApplications=no

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
es.Ajustes=Ajustes de las voces de Tiresias
en.Ajustes=Tiresias voice settings
es.Abrir=Abrir los ajustes, para elegir idiomas y voces
en.Abrir=Open the settings, to choose languages and voices
es.Registrar=Dando de alta las voces...
en.Registrar=Registering the voices...
es.Fallo=Los ficheros se han copiado, pero no se pudieron dar de alta las voces (código %1). Abra «Ajustes de las voces de Tiresias» en el menú Inicio y pulse Aceptar para volver a intentarlo.
en.Fallo=The files were copied, but the voices could not be registered (code %1). Open "Tiresias voice settings" in the Start menu and press OK to try again.
es.Borrar=¿Quiere borrar también sus ajustes y su diccionario de Tiresias?
en.Borrar=Do you also want to delete your Tiresias settings and dictionary?

[Files]
Source: "..\..\dist\sapi\TiresiasVoces.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\sapi\x64\TiresiasSapi.dll"; DestDir: "{app}\x64"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\..\dist\sapi\x86\TiresiasSapi.dll"; DestDir: "{app}\x86"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\{cm:Ajustes}"; Filename: "{app}\TiresiasVoces.exe"

[Run]
Filename: "{app}\TiresiasVoces.exe"; Description: "{cm:Abrir}"; Flags: postinstall nowait skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{app}\TiresiasVoces.exe"; Parameters: "/desregistrar"; RunOnceId: "voces"; Flags: waituntilterminated

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  Codigo: Integer;
begin
  if CurStep <> ssPostInstall then
    exit;
  WizardForm.StatusLabel.Caption := CustomMessage('Registrar');
  if not Exec(ExpandConstant('{app}\TiresiasVoces.exe'), '/registrar', '', SW_HIDE, ewWaitUntilTerminated, Codigo) or (Codigo <> 0) then
    SuppressibleMsgBox(FmtMessage(CustomMessage('Fallo'), [IntToStr(Codigo)]), mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Carpeta: String;
begin
  Carpeta := ExpandConstant('{userappdata}\TiresiasTTS');
  if (CurUninstallStep = usPostUninstall) and DirExists(Carpeta) then
    if SuppressibleMsgBox(CustomMessage('Borrar'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(Carpeta, True, True, True);
end;
