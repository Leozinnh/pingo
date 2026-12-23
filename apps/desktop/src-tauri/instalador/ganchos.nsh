; O que o instalador do Tauri faz a mais no caso do Pingo.

Var PrimeiraVez

!macro NSIS_HOOK_PREINSTALL
  StrCpy $PrimeiraVez 1
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $PrimeiraVez 0
  ${EndIf}
!macroend

; O Pingo abre junto com o Windows. Em uma atualização, vale o que a pessoa escolheu no menu.
; O nome e o caminho entre aspas são os mesmos de `src/inicio.rs`.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $PrimeiraVez = 1
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
!macroend
