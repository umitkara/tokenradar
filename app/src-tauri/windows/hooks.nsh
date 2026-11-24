; TokenRadar installer hooks (Step 12, ADR-036), included by installer.nsi.
;
; The CLI does the risky edits: NSIS strings stop at 1024 characters, so reading a long user PATH
; here and writing it back would cut it. `tokenradar path add|remove` keeps the value's type and
; length intact. Messages are picked by the installer language (Turkish 1055, English otherwise).

!define TR_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define TR_STARTUP_APPROVED_KEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
; Value name tauri-plugin-autostart writes (main.rs).
!define TR_AUTOSTART_VALUE "TokenRadar"
; Paths::platform() in tokenradar-core; the install directory is kept apart from it.
!define TR_DATA_DIR "$LOCALAPPDATA\TokenRadar"
!define TR_CLI "$INSTDIR\bin\tokenradar.exe"

; Set when the old CLI could not be moved aside, so the installer reports a failure.
Var TrCliStuck

; Old CLIs moved aside by earlier installs. A copy that is still running stays until the next run.
!macro TR_SWEEP_OLD_CLIS
  Delete "${TR_CLI}.*.old"
!macroend

; Claude Code starts the CLI for every statusline refresh, so an update often finds it running.
; Windows refuses to overwrite a running exe, and a silent installer skips files it cannot write,
; which used to leave a stale CLI behind with exit code 0. A running exe can still be renamed,
; so move it aside and let the File command write a fresh copy under the original name.
!macro NSIS_HOOK_PREINSTALL
  StrCpy $TrCliStuck 0
  !insertmacro TR_SWEEP_OLD_CLIS
  ${If} ${FileExists} "${TR_CLI}"
    ClearErrors
    Delete "${TR_CLI}"
    ${If} ${Errors}
      ; Retry briefly: a scanner can hold the file without delete sharing for a moment.
      ${For} $1 1 10
        System::Call 'kernel32::GetTickCount() i .r0'
        ClearErrors
        Rename "${TR_CLI}" "${TR_CLI}.$0.old"
        ${IfNot} ${Errors}
          ${ExitFor}
        ${EndIf}
        Sleep 300
      ${Next}
      ${If} ${FileExists} "${TR_CLI}"
        StrCpy $TrCliStuck 1
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $TrCliStuck = 1
    ; The interactive installer already offered Retry on the file; a silent one skipped it.
    SetErrorLevel 2
  ${EndIf}

  ; Idempotent, so updates run it too: the CLI skips a directory that is already on PATH.
  nsExec::ExecToLog '"$INSTDIR\bin\tokenradar.exe" path add'
  Pop $0
  ${If} $0 == 3
  ${AndIf} $PassiveMode <> 1
  ${AndIfNot} ${Silent}
    ${If} $LANGUAGE == 1055
      MessageBox MB_ICONEXCLAMATION|MB_OK "Kullanıcı PATH'iniz çok uzun olduğu için tokenradar komutu PATH'e eklenmedi.$\n$\nKomutu kullanmak için şu dizini PATH'e elle ekleyin:$\n$INSTDIR\bin"
    ${Else}
      MessageBox MB_ICONEXCLAMATION|MB_OK "Your user PATH is too long, so the tokenradar command was not added to it.$\n$\nTo use the command, add this directory to PATH yourself:$\n$INSTDIR\bin"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Otherwise the leftovers keep bin\ from being removed.
  !insertmacro TR_SWEEP_OLD_CLIS
  ; An update (and, with our template, every uninstall the installer starts) keeps everything.
  ${If} $UpdateMode <> 1
    ; Close the app first, so cancelling here leaves Claude Code's settings and PATH untouched.
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

    ; Claude Code would otherwise run a statusline command that no longer exists. The CLI restores
    ; the user's previous command and keeps a backup of settings.json (ADR-009).
    nsExec::ExecToLog '"$INSTDIR\bin\tokenradar.exe" statusline uninstall --all --yes'
    Pop $0
    ${If} $0 != 0
    ${AndIf} $PassiveMode <> 1
    ${AndIfNot} ${Silent}
      ${If} $LANGUAGE == 1055
        MessageBox MB_ICONEXCLAMATION|MB_OK "TokenRadar'ın statusline köprüsü Claude Code ayarlarından kaldırılamadı.$\n$\nKaldırma tamamlandıktan sonra Claude Code'un settings.json dosyasını açın (genellikle %USERPROFILE%\.claude\settings.json) ve tokenradar.exe çalıştıran $\"statusLine$\" girdisini silin. Yedekler aynı dizinde settings.json.tokenradar-….bak adıyla durur."
      ${Else}
        MessageBox MB_ICONEXCLAMATION|MB_OK "TokenRadar could not remove its statusline bridge from Claude Code's settings.$\n$\nAfter the uninstall, open Claude Code's settings.json (usually %USERPROFILE%\.claude\settings.json) and delete the $\"statusLine$\" entry that runs tokenradar.exe. Backups sit next to it as settings.json.tokenradar-….bak."
      ${EndIf}
    ${EndIf}

    ; Claude Code would otherwise look for a mod folder that is gone (ADR-047). The folder goes
    ; too: Claude Code writes generated types into it, which the file list does not know.
    nsExec::ExecToLog '"$INSTDIR\bin\tokenradar.exe" mod uninstall --all --yes'
    Pop $0
    ${If} $0 != 0
    ${AndIf} $PassiveMode <> 1
    ${AndIfNot} ${Silent}
      ${If} $LANGUAGE == 1055
        MessageBox MB_ICONEXCLAMATION|MB_OK "TokenRadar'ın Claude Code mod'u ayarlardan kaldırılamadı.$\n$\nKaldırma tamamlandıktan sonra Claude Code'un settings.json dosyasını açın ve $\"env$\" içindeki CLAUDE_CODE_PLUGIN_DIRS değerinden $INSTDIR\claude-code yolunu silin."
      ${Else}
        MessageBox MB_ICONEXCLAMATION|MB_OK "TokenRadar could not remove its Claude Code mod from the settings.$\n$\nAfter the uninstall, open Claude Code's settings.json and delete $INSTDIR\claude-code from CLAUDE_CODE_PLUGIN_DIRS under $\"env$\"."
      ${EndIf}
    ${EndIf}
    RMDir /r "$INSTDIR\claude-code"

    nsExec::ExecToLog '"$INSTDIR\bin\tokenradar.exe" path remove'
    Pop $0

    DeleteRegValue HKCU "${TR_RUN_KEY}" "${TR_AUTOSTART_VALUE}"
    DeleteRegValue HKCU "${TR_STARTUP_APPROVED_KEY}" "${TR_AUTOSTART_VALUE}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Tauri's "Delete the application data" box (unchecked by default) also clears TokenRadar's
  ; own data directory; Tauri itself only removes the WebView2 data under the identifier.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "${TR_DATA_DIR}"
  ${EndIf}
!macroend
