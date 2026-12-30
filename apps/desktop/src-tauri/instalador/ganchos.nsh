; O que o instalador do Tauri faz a mais no caso do Pingo.

!include "${TAURIDIR}\instalador\tema.nsh"

Var PrimeiraVez

!macro NSIS_HOOK_PREINSTALL
  StrCpy $PrimeiraVez 1
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $PrimeiraVez 0
  ${EndIf}

  ; Numa atualização, o Pingo que mandou abrir este instalador ainda pode estar se fechando
  ; (ainda mais em PC fraco, onde desmontar o WebView2 leva alguns segundos). Espera ele sumir
  ; antes de trocar os arquivos: assim o Restart Manager não precisa derrubar uma janela que já
  ; está de saída — era aí que dava o "Não consegui fechar o Pingo".
  ${If} $PrimeiraVez = 0
    Push $0
    Push $1
    StrCpy $0 0
    ${DoWhile} $0 < 30
      nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
      Pop $1
      ${If} $1 <> 0
        ${ExitDo} ; não está mais rodando
      ${EndIf}
      Sleep 500
      IntOp $0 $0 + 1
    ${Loop}
    Sleep 400 ; um respiro para o Windows soltar o arquivo
    Pop $1
    Pop $0
  ${EndIf}

  !insertmacro PINGO_FALAR "Dobrando o moletom e enrolando o fio do fone..."
  !insertmacro PINGO_FALAR "Procurando o melhor canto da tela..."
  !insertmacro PINGO_FALAR "Trazendo a mudança. Essa caixa pesa, viu?"
!macroend

; O Pingo abre junto com o Windows. Em uma atualização, vale o que a pessoa escolheu no menu.
; O nome e o caminho entre aspas são os mesmos de `src/inicio.rs`.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $PrimeiraVez = 1
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}

  !insertmacro PINGO_FALAR "Passando o café antes do primeiro commit..."
  !insertmacro PINGO_FALAR "Ajeitando o topete... pronto!"
  ; Deu tudo certo: vai direto para a festa. Se der erro, a página fica aberta com os detalhes.
  ${IfNot} ${Silent}
    SetAutoClose true
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro PINGO_FALAR "Guardando a caneca na mochila..."
  !insertmacro PINGO_FALAR "Dando tchau para a barra de tarefas..."
  !insertmacro PINGO_FALAR "Apagando a luz do fone..."
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro PINGO_FALAR "Fui! Se bater saudade, o instalador sabe o caminho."
!macroend
