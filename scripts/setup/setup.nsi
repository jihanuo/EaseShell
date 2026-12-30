Unicode true
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
!include WordFunc.nsh
!include nsDialogs.nsh
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\EaseShell"
!define PS "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
Name "EaseShell"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\EaseShell"
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
BrandingText "EaseShell  v${VER}"
VIProductVersion "${VER}.0"
VIAddVersionKey "ProductName" "EaseShell"
VIAddVersionKey "FileDescription" "EaseShell Setup"
VIAddVersionKey "FileVersion" "${VER}"
VIAddVersionKey "LegalCopyright" "EaseShell contributors · MIT"
!define MUI_ICON "..\..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\..\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING
Var desk
Var menu
Var path
Var folder
Var dialog
Var updating
Var wipe
Var previous
Page custom Options SaveOptions
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\easeshell.exe"
!insertmacro MUI_PAGE_FINISH
UninstPage custom un.Options un.Save
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
LangString Intro 1033 "Lightweight SSH terminal and visual SFTP"
LangString Intro 2052 "轻量、快速、方便的 SSH 终端与可视化文件管理器"
LangString Desktop 1033 "Create a desktop shortcut"
LangString Desktop 2052 "创建桌面快捷方式"
LangString Menu 1033 "Add to the Start menu"
LangString Menu 2052 "添加到开始菜单"
LangString PathOpt 1033 "Add to my PATH (new terminals)"
LangString PathOpt 2052 "添加到当前用户 PATH（新终端生效）"
LangString Place 1033 "Install for this user"
LangString Place 2052 "为当前用户安装"
LangString Remove 1033 "Remove EaseShell"
LangString Remove 2052 "卸载 EaseShell"
LangString Keep 1033 "Your settings and hosts will be kept. Portable folders and Windows credentials are untouched."
LangString Keep 2052 "默认保留主机和设置。便携目录与 Windows 凭据不会被删除。"
LangString WipeOpt 1033 "Also delete the local workspace database and its backups"
LangString WipeOpt 2052 "同时删除本机工作区数据库和备份"
LangString Busy 1033 "Exit EaseShell before continuing."
LangString Busy 2052 "请先退出 EaseShell，再继续操作。"
LangString Newer 1033 "A newer version of EaseShell is already installed."
LangString Newer 2052 "本机已安装更高版本的 EaseShell。"
LangString BadFolder 1033 "Choose an empty local folder or the existing EaseShell installation."
LangString BadFolder 2052 "请选择空的本地目录，或原 EaseShell 安装目录。"
LangString Runtime 1033 "Install Microsoft Edge WebView2 Runtime and try again."
LangString Runtime 2052 "请先安装 Microsoft Edge WebView2 运行时，再重试。"
LangString PathFail 1033 "PATH could not be updated."
LangString PathFail 2052 "未能更新 PATH。"
Function .onInit
  StrCpy $updating 0
  ReadRegStr $previous HKCU "${KEY}" "InstallLocation"
  StrCpy $desk 1
  StrCpy $menu 1
  StrCpy $path 0
  ${If} $previous != ""
    ReadRegStr $0 HKCU "${KEY}" DisplayVersion
    ${VersionCompare} "$0" "${VER}" $1
    ${If} $1 == 1
      MessageBox MB_ICONSTOP|MB_OK "$(Newer)" /SD IDOK
      SetErrorLevel 17
      Abort
    ${EndIf}
    StrCpy $INSTDIR $previous
    ReadRegDWORD $desk HKCU "${KEY}" Desktop
    ReadRegDWORD $menu HKCU "${KEY}" Menu
    ReadRegDWORD $path HKCU "${KEY}" PathOwned
  ${EndIf}
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    StrCpy $updating 1
    SetSilent silent
  ${EndIf}
  ClearErrors
  ${GetOptions} $0 "/ADDPATH" $1
  IfErrors +2
    StrCpy $path 1
  ClearErrors
FunctionEnd
Function Options
  !insertmacro MUI_HEADER_TEXT "EaseShell  v${VER}" "$(Intro)"
  nsDialogs::Create 1018
  Pop $dialog
  ${NSD_CreateLabel} 0 4u 100% 13u "$(Place)"
  Pop $0
  ${NSD_CreateDirRequest} 0 23u 86% 15u "$INSTDIR"
  Pop $folder
  ${NSD_CreateBrowseButton} 88% 22u 12% 17u "..."
  Pop $1
  ${NSD_OnClick} $1 Browse
  ${If} $previous != ""
    EnableWindow $folder 0
    EnableWindow $1 0
  ${EndIf}
  ${NSD_CreateCheckbox} 0 53u 100% 15u "$(Desktop)"
  Pop $2
  ${NSD_SetState} $2 $desk
  ${NSD_CreateCheckbox} 0 76u 100% 15u "$(Menu)"
  Pop $3
  ${NSD_SetState} $3 $menu
  ${NSD_CreateCheckbox} 0 99u 100% 15u "$(PathOpt)"
  Pop $4
  ${NSD_SetState} $4 $path
  nsDialogs::Show
FunctionEnd
Function Browse
  Pop $0
  nsDialogs::SelectFolderDialog "$(Place)" "$INSTDIR"
  Pop $0
  StrCmp $0 error +2
    ${NSD_SetText} $folder "$0"
FunctionEnd
Function SaveOptions
  ${NSD_GetText} $folder $INSTDIR
  ${NSD_GetState} $2 $desk
  ${NSD_GetState} $3 $menu
  ${NSD_GetState} $4 $path
FunctionEnd
Function un.Options
  !insertmacro MUI_HEADER_TEXT "$(Remove)" "EaseShell  v${VER}"
  nsDialogs::Create 1018
  Pop $dialog
  ${NSD_CreateLabel} 0 8u 100% 34u "$(Keep)"
  Pop $0
  ${NSD_CreateCheckbox} 0 59u 100% 22u "$(WipeOpt)"
  Pop $wipe
  nsDialogs::Show
FunctionEnd
Function un.Save
  ${NSD_GetState} $wipe $wipe
FunctionEnd
!macro Fail Reason
  MessageBox MB_ICONSTOP|MB_OK "$(${Reason})" /SD IDOK
  !if "${Reason}" == "BadFolder"
    SetErrorLevel 11
  !else if "${Reason}" == "Runtime"
    SetErrorLevel 12
  !else if "${Reason}" == "Busy"
    SetErrorLevel 13
  !else
    SetErrorLevel 14
  !endif
  Abort
!macroend
!macro CheckClosed
  ${If} ${FileExists} "$INSTDIR\easeshell.exe"
    StrCpy $9 "$INSTDIR\easeshell.exe"
    System::Call 'kernel32::CreateFileW(w r9,i 0x40000000,i 0,p 0,i 3,i 0,p 0)p.r8'
    ${If} $8 == -1
      !insertmacro Fail Busy
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r8)'
  ${EndIf}
!macroend
!macro Host Action
  nsExec::ExecToStack '"${PS}" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$PLUGINSDIR\host.ps1" ${Action} "$INSTDIR"'
  Pop $5
  Pop $6
!macroend
Section
  ; A new destination need not exist. Reject relative paths and drive roots.
  StrCpy $8 $INSTDIR 2 1
  StrCpy $9 $INSTDIR "" 3
  StrCmp $8 ":\" 0 invalidPath
  StrCmp $9 "" invalidPath validPath
  invalidPath:
    MessageBox MB_ICONSTOP|MB_OK "$(BadFolder)" /SD IDOK
    SetErrorLevel 15
    Abort
  validPath:
  ${If} $previous != ""
    ${If} $INSTDIR != $previous
    ${OrIfNot} ${FileExists} "$INSTDIR\EaseShell.install"
      MessageBox MB_ICONSTOP|MB_OK "$(BadFolder)" /SD IDOK
      SetErrorLevel 16
      Abort
    ${EndIf}
  ${ElseIf} ${FileExists} "$INSTDIR\*.*"
    FindFirst $0 $1 "$INSTDIR\*.*"
    loop:
    StrCmp $1 "" done
    StrCmp $1 "." next
    StrCmp $1 ".." next
    FindClose $0
    !insertmacro Fail BadFolder
    next:
    FindNext $0 $1
    Goto loop
    done:
    FindClose $0
  ${EndIf}
  ${If} $updating == 1
    ${If} $previous == ""
      !insertmacro Fail BadFolder
    ${EndIf}
    Sleep 1500
  ${EndIf}
  !insertmacro CheckClosed
  InitPluginsDir
  File /oname=$PLUGINSDIR\host.ps1 "host.ps1"
  ReadRegStr $9 HKLM "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $9 "" 0 haveRuntime
  ReadRegStr $9 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $9 "" 0 haveRuntime
  !insertmacro Host runtime
  ${If} $5 != 0
    !insertmacro Fail Runtime
  ${EndIf}
  haveRuntime:
  SetOutPath "$INSTDIR"
  File "${INPUT}\easeshell.exe"
  File "${INPUT}\WebView2Loader.dll"
  !if /FileExists "${INPUT}\libunwind.dll"
    File "${INPUT}\libunwind.dll"
  !endif
  File "${INPUT}\LICENSE.txt"
  File "${INPUT}\README.txt"
  File "${INPUT}\THIRD_PARTY_NOTICES.txt"
  FileOpen $0 "$INSTDIR\EaseShell.install" w
  FileWrite $0 "${VER}"
  FileClose $0
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${KEY}" DisplayName "EaseShell"
  WriteRegStr HKCU "${KEY}" Publisher "EaseShell contributors"
  WriteRegStr HKCU "${KEY}" DisplayVersion "${VER}"
  WriteRegStr HKCU "${KEY}" InstallLocation "$INSTDIR"
  WriteRegStr HKCU "${KEY}" DisplayIcon "$INSTDIR\easeshell.exe"
  WriteRegStr HKCU "${KEY}" UninstallString '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegDWORD HKCU "${KEY}" NoRepair 1
  WriteRegDWORD HKCU "${KEY}" NoModify 1
  ${If} $desk == 1
    CreateShortcut "$DESKTOP\EaseShell.lnk" "$INSTDIR\easeshell.exe"
  ${ElseIf} $previous != ""
    Delete "$DESKTOP\EaseShell.lnk"
  ${EndIf}
  ${If} $menu == 1
    CreateShortcut "$SMPROGRAMS\EaseShell.lnk" "$INSTDIR\easeshell.exe"
  ${ElseIf} $previous != ""
    Delete "$SMPROGRAMS\EaseShell.lnk"
  ${EndIf}
  WriteRegDWORD HKCU "${KEY}" Desktop $desk
  WriteRegDWORD HKCU "${KEY}" Menu $menu
  ReadRegDWORD $7 HKCU "${KEY}" PathOwned
  ${If} $path == 1
  ${AndIf} $7 != 1
    !insertmacro Host add
    ${If} $5 != 0
      StrCpy $path 0
      ${If} $5 != 2
        MessageBox MB_OK "$(PathFail)" /SD IDOK
      ${EndIf}
    ${EndIf}
  ${ElseIf} $path == 0
  ${AndIf} $7 == 1
    !insertmacro Host remove
    ${If} $5 != 0
      StrCpy $path 1
      MessageBox MB_OK "$(PathFail)" /SD IDOK
    ${EndIf}
  ${EndIf}
  WriteRegDWORD HKCU "${KEY}" PathOwned $path
  SendMessage 0xffff 0x001A 0 "STR:Environment" /TIMEOUT=2000
  ${If} $updating == 1
    Exec '"$INSTDIR\easeshell.exe"'
  ${EndIf}
SectionEnd
Section "Uninstall"
  ReadRegStr $previous HKCU "${KEY}" InstallLocation
  ${If} $previous != $INSTDIR
  ${OrIfNot} ${FileExists} "$INSTDIR\EaseShell.install"
    !insertmacro Fail BadFolder
  ${EndIf}
  !insertmacro CheckClosed
  ReadRegDWORD $7 HKCU "${KEY}" PathOwned
  ${If} $7 == 1
    InitPluginsDir
    File /oname=$PLUGINSDIR\host.ps1 "host.ps1"
    !insertmacro Host remove
    ${If} $5 != 0
      !insertmacro Fail PathFail
    ${EndIf}
    SendMessage 0xffff 0x001A 0 "STR:Environment" /TIMEOUT=2000
  ${EndIf}
  ReadRegDWORD $7 HKCU "${KEY}" Desktop
  StrCmp $7 1 0 +2
    Delete "$DESKTOP\EaseShell.lnk"
  ReadRegDWORD $7 HKCU "${KEY}" Menu
  StrCmp $7 1 0 +2
    Delete "$SMPROGRAMS\EaseShell.lnk"
  Delete "$INSTDIR\easeshell.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\libunwind.dll"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.txt"
  Delete "$INSTDIR\EaseShell.install"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
  ${If} $wipe == 1
    Delete "$APPDATA\dev.easeshell.client\workspace.sqlite3"
    Delete "$APPDATA\dev.easeshell.client\workspace.sqlite3-wal"
    Delete "$APPDATA\dev.easeshell.client\workspace.sqlite3-shm"
    Delete "$APPDATA\dev.easeshell.client\workspace.v*.sqlite3"
  ${EndIf}
SectionEnd
