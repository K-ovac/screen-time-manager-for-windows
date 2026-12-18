; Screen Time Manager - Inno Setup installer
; Build from the repository root with:
;   ISCC.exe /DAppVersion=<version> installer\ScreenTimeManager.iss
; The output is installer\Output\ScreenTimeManager-Setup-<version>.exe

#ifndef AppVersion
  #define AppVersion "1.0.40"
#endif

[Setup]
AppId={{2E6B8B8E-3C93-4F49-9D97-3D8F7395B7A1}
AppName=Screen Time Manager
AppVersion={#AppVersion}
AppVerName=Screen Time Manager {#AppVersion}
AppPublisher=Screen Time Manager
DefaultDirName={autopf}\ScreenTimeManager
DefaultGroupName=Screen Time Manager
DisableProgramGroupPage=yes
DisableReadyMemo=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=Output
OutputBaseFilename=ScreenTimeManager-Setup-{#AppVersion}
SetupIconFile=..\resources\app.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=Screen Time Manager
UninstallDisplayIcon={app}\screen-time-manager.exe
; The application is intentionally not started by the installer:
; it must start later under the selected child account at logon.

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.SelectUserTitle=Select the child's Windows account
en.SelectUserDesc=Choose the local Windows account that should use Screen Time Manager. The program will only run for this account.
en.SelectUserLabel=Windows account:
en.NoUsers=No local user accounts were found.
en.UserRequired=Please select a Windows account to continue.
en.TaskError=Could not create the scheduled task or write the configuration. Make sure you are running as administrator.
en.FinishedLogin=Please log in to the %1 account; the program will launch automatically.
en.UninstallRemoveSettings=Also remove Screen Time Manager settings and history for all users?
de.SelectUserTitle=Windows-Konto des Kindes auswählen
de.SelectUserDesc=Wählen Sie das lokale Windows-Konto, das Screen Time Manager verwenden soll. Das Programm läuft nur für dieses Konto.
de.SelectUserLabel=Windows-Konto:
de.NoUsers=Keine lokalen Benutzerkonten gefunden.
de.UserRequired=Bitte wählen Sie ein Windows-Konto, um fortzufahren.
de.TaskError=Die geplante Aufgabe konnte nicht erstellt oder die Konfiguration nicht geschrieben werden. Stellen Sie sicher, dass Sie als Administrator angemeldet sind.
de.FinishedLogin=Bitte melden Sie sich beim Konto %1 an; das Programm startet dann automatisch.
de.UninstallRemoveSettings=Auch die Einstellungen und den Verlauf von Screen Time Manager für alle Benutzer entfernen?
ru.SelectUserTitle=Выберите учётную запись ребёнка
ru.SelectUserDesc=Выберите локальную учётную запись Windows, для которой должен работать Screen Time Manager. Программа будет запускаться только для этого пользователя.
ru.SelectUserLabel=Учётная запись Windows:
ru.NoUsers=Локальные учётные записи не найдены.
ru.UserRequired=Выберите учётную запись Windows, чтобы продолжить.
ru.TaskError=Не удалось создать задачу планировщика или записать конфигурацию. Убедитесь, что установка запущена от имени администратора.
ru.FinishedLogin=Войдите в учётную запись %1; программа запустится автоматически.
ru.UninstallRemoveSettings=Также удалить настройки и историю Screen Time Manager для всех пользователей?

[Files]
Source: "..\target\release\screen-time-manager.exe"; DestDir: "{app}"; Flags: ignoreversion

[UninstallDelete]
Type: filesandordirs; Name: "{commonappdata}\ScreenTimeManager"

[Code]
var
  UserPage: TWizardPage;
  UserCombo: TNewComboBox;
  SelectedUser: String;
  RemoveSettings: Boolean;

function PsQuote(S: String): String;
begin
  Result := StringReplace(S, '''', '''''', [rfReplaceAll]);
end;

function RunPowerShell(const Script: String): Boolean;
var
  Params: String;
  ResultCode: Integer;
begin
  Params := '-NoProfile -ExecutionPolicy Bypass -Command "' + Script + '"';
  Result := Exec('powershell.exe', Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode)
    and (ResultCode = 0);
end;

procedure LoadLocalUsers(Combo: TNewComboBox);
var
  TempFile, Script, Params: String;
  ResultCode, I: Integer;
  Lines: TArrayOfString;
  Name: String;
begin
  TempFile := ExpandConstant('{tmp}\local_users.txt');
  DeleteFile(TempFile);
  Script := 'try { $names = Get-LocalUser | Where-Object { $_.Name -notin @(''Administrator'',''Guest'',''DefaultAccount'',''WDAGUtilityAccount'') } | ForEach-Object { $_.Name } } catch { $names = Get-WmiObject Win32_UserAccount -Filter ''LocalAccount=True'' | Where-Object { $_.Name -notin @(''Administrator'',''Guest'',''DefaultAccount'',''WDAGUtilityAccount'') } | ForEach-Object { $_.Name } }; [System.IO.File]::WriteAllLines(''' + PsQuote(TempFile) + ''', [string[]]$names, (New-Object System.Text.UTF8Encoding($true)))';
  Params := '-NoProfile -ExecutionPolicy Bypass -Command "' + Script + '"';
  Exec('powershell.exe', Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  if LoadStringsFromFile(TempFile, Lines) then
  begin
    for I := 0 to GetArrayLength(Lines) - 1 do
    begin
      Name := Trim(Lines[I]);
      if Name <> '' then
        Combo.Items.Add(Name);
    end;
  end;
  DeleteFile(TempFile);
end;

function InstallTask(const UserName: String): Boolean;
var
  Script, CfgDir, AppExe: String;
begin
  CfgDir := ExpandConstant('{commonappdata}') + '\ScreenTimeManager';
  AppExe := ExpandConstant('{app}') + '\screen-time-manager.exe';
  Script :=
    '$ErrorActionPreference = ''Stop''; ' +
    '$user = ''' + PsQuote(UserName) + '''; ' +
    '$cfgDir = ''' + PsQuote(CfgDir) + '''; ' +
    'New-Item -ItemType Directory -Force -Path $cfgDir | Out-Null; ' +
    '[System.IO.File]::WriteAllText((Join-Path $cfgDir ''allowed_user.txt''), $user, (New-Object System.Text.UTF8Encoding($false))); ' +
    '$taskName = ''ScreenTimeManager''; ' +
    '$existing = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue; ' +
    'if ($existing) { Unregister-ScheduledTask -TaskName $taskName -Confirm:$false }; ' +
    '$action = New-ScheduledTaskAction -Execute ''' + PsQuote(AppExe) + '''; ' +
    '$trigger = New-ScheduledTaskTrigger -AtLogOn -User $user; ' +
    '$principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited; ' +
    '$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Days 0) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1); ' +
    '$task = New-ScheduledTask -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Description ''Screen Time Manager - Manages daily computer time limits''; ' +
    'Register-ScheduledTask -TaskName $taskName -InputObject $task | Out-Null';
  Result := RunPowerShell(Script);
end;

procedure InitializeWizard;
begin
  UserPage := CreateCustomPage(wpSelectTasks, CustomMessage('SelectUserTitle'), CustomMessage('SelectUserDesc'));
  UserCombo := TNewComboBox.Create(UserPage);
  UserCombo.Parent := UserPage.Surface;
  UserCombo.Left := 0;
  UserCombo.Top := ScaleY(16);
  UserCombo.Width := UserPage.SurfaceWidth;
  UserCombo.Height := ScaleY(24);
  UserCombo.Style := csDropDownList;
  LoadLocalUsers(UserCombo);
  if UserCombo.Items.Count = 0 then
    SuppressibleMsgBox(CustomMessage('NoUsers'), mbError, MB_OK, IDOK);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (UserPage <> nil) and (CurPageID = UserPage.ID) then
  begin
    if UserCombo.ItemIndex < 0 then
    begin
      MsgBox(CustomMessage('UserRequired'), mbError, MB_OK);
      Result := False;
    end
    else
      SelectedUser := UserCombo.Items[UserCombo.ItemIndex];
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    if not InstallTask(SelectedUser) then
      SuppressibleMsgBox(CustomMessage('TaskError'), mbError, MB_OK, IDOK);
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpFinished then
    WizardForm.FinishedLabel.Caption := FmtMessage(CustomMessage('FinishedLogin'), [SelectedUser]);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Script: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    RunPowerShell(
      '$ErrorActionPreference = ''SilentlyContinue''; ' +
      'Stop-ScheduledTask -TaskName ''ScreenTimeManager'' -ErrorAction SilentlyContinue; ' +
      'Unregister-ScheduledTask -TaskName ''ScreenTimeManager'' -Confirm:$false -ErrorAction SilentlyContinue; ' +
      'Stop-Process -Name ''screen-time-manager'' -Force -ErrorAction SilentlyContinue');
    RemoveSettings := MsgBox(CustomMessage('UninstallRemoveSettings'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    if RemoveSettings then
    begin
      Script :=
        'Get-ChildItem -Path ''C:\Users'' -Directory -ErrorAction SilentlyContinue | ForEach-Object { ' +
        'Remove-Item -Path (Join-Path $_.FullName ''.screen-time-manager'') -Recurse -Force -ErrorAction SilentlyContinue; ' +
        'Remove-Item -Path (Join-Path $_.FullName ''AppData\Roaming\ScreenTimeManager'') -Recurse -Force -ErrorAction SilentlyContinue }';
      RunPowerShell(Script);
      DelTree(ExpandConstant('{localappdata}\.screen-time-manager'), True, True, True);
      DelTree(ExpandConstant('{userappdata}\ScreenTimeManager'), True, True, True);
    end;
  end;
end;
