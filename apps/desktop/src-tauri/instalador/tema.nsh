; O visual do instalador: fundo escuro do painel do Pingo, ele acenando na entrada, digitando
; enquanto instala, dando festa no fim e indo embora de mochila na desinstalação.
;
; Usa só o que já vem no NSIS (nsDialogs e System). As imagens saem de
; `scripts/imagens-instalador.py`. Nada aqui muda o que é instalado: isso continua em
; `ganchos.nsh` e no modelo do Tauri. No modo silencioso nada deste arquivo roda.

!define PINGO_IMAGENS "${TAURIDIR}\instalador\imagens"

!define PINGO_PAGINA "18112E"
!define PINGO_BARRA "120C24"
!define PINGO_CAMPO "2C2050"
!define PINGO_ROXO "7C3AED"
!define PINGO_TEXTO "F5F2FF"
!define PINGO_SUAVE "BDB0E6"

; Quadros de cada tira e o pedaço do painel (354 x 543) que se mexe, como no gerador.
!define PINGO_QUADROS_BOAS_VINDAS 13
!define PINGO_QUADROS_FESTA 20
!define PINGO_QUADROS_TRISTE 12
!define PINGO_PAINEL_L 354
!define PINGO_PAINEL_A 543
!define PINGO_JANELA_X 12
!define PINGO_JANELA_Y 96
!define PINGO_JANELA_L 318
!define PINGO_JANELA_A 390

SetFont "Segoe UI" 9

!define MUI_ICON "${PINGO_IMAGENS}\instalar.ico"
!define MUI_UNICON "${PINGO_IMAGENS}\desinstalar.ico"
!define MUI_BGCOLOR "${PINGO_PAGINA}"
!define MUI_TEXTCOLOR "${PINGO_TEXTO}"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "${PINGO_IMAGENS}\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "${PINGO_IMAGENS}\cabecalho-triste.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${PINGO_IMAGENS}\boas-vindas.bmp"
!define MUI_INSTFILESPAGE_COLORS "${PINGO_TEXTO} ${PINGO_BARRA}"
!define MUI_CUSTOMFUNCTION_GUIINIT PingoJanela
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.PingoJanela

Var PingoCtl       ; controle que a próxima função vai arrumar
Var PingoX
Var PingoY
Var PingoL
Var PingoA
Var PingoArquivo   ; bitmap de origem
Var PingoQuadros   ; quantos quadros há nele, lado a lado
Var PingoImagem    ; último bitmap pronto
Var PingoTira      ; memória com os bitmaps prontos da animação
Var PingoTotal
Var PingoVez
Var PingoTela      ; onde a animação aparece
Var PingoEndereco
Var PingoFundo
Var PingoBotao     ; faixa roxa por cima do botão principal
Var PingoFonteBotao
Var PingoFonteTitulo
Var PingoFonteFrase
Var PingoPagina
Var PingoVersao    ; versão que já estava instalada
Var PingoTitulo    ; título e conversa da página de boas-vindas
Var PingoFrase

; Move um controle; as medidas são unidades de diálogo, que crescem junto com a letra.
!macro PINGO_LUGAR UN CTL X Y L A
  StrCpy $PingoCtl ${CTL}
  StrCpy $PingoX ${X}
  StrCpy $PingoY ${Y}
  StrCpy $PingoL ${L}
  StrCpy $PingoA ${A}
  Call ${UN}PingoLugar
!macroend

!macro PINGO_ESCURO CTL
  System::Call 'uxtheme::SetWindowTheme(p ${CTL}, w "DarkMode_Explorer", p 0)'
  SetCtlColors ${CTL} "${PINGO_TEXTO}" "${PINGO_PAGINA}"
!macroend

!macro PINGO_PRINCIPAL UN TEXTO
  !if "${TEXTO}" != ""
    SendMessage $mui.Button.Next ${WM_SETTEXT} 0 "STR:${TEXTO}"
  !endif
  Call ${UN}PingoBotaoPrincipal
!macroend

; Quem foi movido deixa um pedaço apagado no vizinho; isto redesenha tudo de uma vez.
!macro PINGO_REPINTAR
  System::Call 'user32::RedrawWindow(p $HWNDPARENT, p 0, p 0, i 0x85)'
!macroend

; Uma frase embaixo do Pingo. As linhas técnicas do NSIS vão só para os detalhes.
!macro PINGO_FALAR TEXTO
  ${IfNot} ${Silent}
    SetDetailsPrint both
    DetailPrint "${TEXTO}"
    SetDetailsPrint listonly
    ${If} $PassiveMode <> 1
    ${AndIf} $UpdateMode <> 1
      Sleep 1100
    ${EndIf}
  ${EndIf}
!macroend

!macro PINGO_FUNCOES UN
  Function ${UN}PingoLugar
    System::Store S
    System::Call '*(i $PingoX, i $PingoY, i $PingoL, i $PingoA) p .r1'
    System::Call 'user32::MapDialogRect(p $HWNDPARENT, p r1)'
    System::Call '*$1(i .r2, i .r3, i .r4, i .r5)'
    System::Free $1
    System::Call 'user32::SetWindowPos(p $PingoCtl, p 0, i r2, i r3, i r4, i r5, i 0x14)'
    System::Store L
  FunctionEnd

  ; Reduz cada quadro de $PingoArquivo para $PingoL x $PingoA pixels, com suavização, e guarda
  ; os bitmaps em $PingoTira. O último também fica em $PingoImagem.
  Function ${UN}PingoRecortar
    System::Store S
    ${If} $PingoTira == ""
      System::Alloc 256
      Pop $PingoTira
    ${EndIf}
    System::Call 'user32::LoadImageW(p 0, w "$PingoArquivo", i 0, i 0, i 0, i 0x2010) p .r1'
    System::Alloc 32
    Pop $2
    System::Call 'gdi32::GetObjectW(p r1, i 24, p r2)'
    System::Call '*$2(i, i .r3, i .r4)'
    System::Free $2
    IntOp $3 $3 / $PingoQuadros
    System::Call 'user32::GetDC(p 0) p .r5'
    System::Call 'gdi32::CreateCompatibleDC(p r5) p .r6'
    System::Call 'gdi32::CreateCompatibleDC(p r5) p .r7'
    System::Call 'gdi32::SelectObject(p r6, p r1) p .r8'
    System::Call 'gdi32::SetStretchBltMode(p r7, i 4)'
    System::Call 'gdi32::SetBrushOrgEx(p r7, i 0, i 0, p 0)'
    StrCpy $R0 0
    ${DoWhile} $R0 < $PingoQuadros
      System::Call 'gdi32::CreateCompatibleBitmap(p r5, i $PingoL, i $PingoA) p .r9'
      System::Call 'gdi32::SelectObject(p r7, p r9) p .R1'
      IntOp $R2 $R0 * $3
      System::Call 'gdi32::StretchBlt(p r7, i 0, i 0, i $PingoL, i $PingoA, p r6, i R2, i 0, i r3, i r4, i 0x00CC0020)'
      System::Call 'gdi32::SelectObject(p r7, p R1)'
      IntOp $R3 $R0 * 4
      IntOp $R3 $R3 + $PingoTira
      System::Call '*$R3(p r9)'
      StrCpy $PingoImagem $9
      IntOp $R0 $R0 + 1
    ${Loop}
    System::Call 'gdi32::SelectObject(p r6, p r8)'
    System::Call 'gdi32::DeleteDC(p r6)'
    System::Call 'gdi32::DeleteDC(p r7)'
    System::Call 'user32::ReleaseDC(p 0, p r5)'
    System::Call 'gdi32::DeleteObject(p r1)'
    System::Store L
  FunctionEnd

  ; Cores da janela, faixa do cabeçalho e botões. Roda uma vez, antes da primeira página.
  Function ${UN}PingoJanela
    System::Store S
    ; Barra de título escura; no Windows 11 ela também ganha o roxo do Pingo.
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 20, *i 1, i 4)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 34, *i 0x00CE5276, i 4)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 35, *i 0x00592031, i 4)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 36, *i 0x00FFF2F5, i 4)'
    SetCtlColors $HWNDPARENT "${PINGO_TEXTO}" "${PINGO_PAGINA}"

    ; Os fios cinza e o fundo branco do modelo saem de cena.
    ${ForEach} $1 1034 1036 + 1
      GetDlgItem $2 $HWNDPARENT $1
      System::Call 'user32::SetWindowPos(p r2, p 0, i 0, i 0, i 0, i 0, i 0x14)'
    ${Next}
    GetDlgItem $2 $HWNDPARENT 1045
    System::Call 'user32::SetWindowPos(p r2, p 0, i 0, i 0, i 0, i 0, i 0x14)'

    ; A imagem do cabeçalho ocupa a faixa inteira, embaixo dos textos.
    System::Call '*(i, i, i, i) p .r1'
    System::Call 'user32::GetClientRect(p $HWNDPARENT, p r1)'
    System::Call '*$1(i, i, i .r3, i)'
    GetDlgItem $4 $HWNDPARENT 1018
    System::Call 'user32::GetWindowRect(p r4, p r1)'
    System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p r1, i 2)'
    System::Call '*$1(i, i .r5, i, i)'
    System::Free $1
    IntOp $PingoA $3 * 132
    IntOp $PingoA $PingoA / 1160
    ${If} $PingoA > $5
      StrCpy $PingoA $5
    ${EndIf}
    StrCpy $PingoL $3
    StrCpy $PingoArquivo "$PLUGINSDIR\modern-header.bmp"
    StrCpy $PingoQuadros 1
    Call ${UN}PingoRecortar
    System::Call 'user32::GetWindowLongW(p $mui.Header.Image, i -16) i .r6'
    IntOp $6 $6 | 0x04000000
    System::Call 'user32::SetWindowLongW(p $mui.Header.Image, i -16, i r6)'
    System::Call 'user32::SetWindowPos(p $mui.Header.Image, p 1, i 0, i 0, i r3, i $PingoA, i 0x10)'
    SendMessage $mui.Header.Image 0x172 0 $PingoImagem
    !insertmacro PINGO_LUGAR "${UN}" $mui.Header.Text 14 6 178 11
    !insertmacro PINGO_LUGAR "${UN}" $mui.Header.SubText 14 18 178 10
    CreateFont $mui.Header.Text.Font "$(^Font)" 12 700
    SendMessage $mui.Header.Text ${WM_SETFONT} $mui.Header.Text.Font 0
    SetCtlColors $mui.Header.SubText "${PINGO_SUAVE}" "${PINGO_PAGINA}"

    ; O rodapé
    System::Call 'user32::ShowWindow(p $mui.Branding.Background, i 0)'
    System::Call 'user32::SetWindowPos(p $mui.Branding.Background, p 0, i 0, i 0, i 0, i 0, i 0x14)'
    EnableWindow $mui.Branding.Text 1
    ; A faixa escura dele começa onde termina a página inteira (1044) e fica atrás de tudo.
    System::Call '*(i, i, i, i) p .r1'
    GetDlgItem $2 $HWNDPARENT 1044
    System::Call 'user32::GetWindowRect(p r2, p r1)'
    System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p r1, i 2)'
    System::Call '*$1(i, i, i, i .r5)'
    System::Free $1
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x54000000, i 0, i r5, i r3, i 2000, p $HWNDPARENT, p 0, p 0, p 0) p .r4'
    SetCtlColors $4 "${PINGO_TEXTO}" "${PINGO_BARRA}"
    System::Call 'user32::SetWindowPos(p r4, p 1, i 0, i 0, i 0, i 0, i 0x13)'
    SetCtlColors $mui.Branding.Text "8D7CC4" "${PINGO_BARRA}"
    SendMessage $mui.Branding.Text ${WM_SETTEXT} 0 "STR:${PRODUCTNAME} ${VERSION}"
    ; O nome e a versão ficam na linha dos botões, alinhados com os textos da página.
    System::Call '*(i 0, i 0, i 0, i 0) p .r1'
    System::Call 'user32::GetWindowRect(p $mui.Button.Cancel, p r1)'
    System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p r1, i 2)'
    System::Call '*$1(i, i .r5, i, i .r6)'
    IntOp $6 $6 - $5
    System::Call '*$1(i 14, i 0, i 90, i 0)'
    System::Call 'user32::MapDialogRect(p $HWNDPARENT, p r1)'
    System::Call '*$1(i .r3, i, i .r4, i)'
    System::Free $1
    System::Call 'user32::SetWindowLongW(p $mui.Branding.Text, i -16, i 0x50000200)'
    System::Call 'user32::SetWindowPos(p $mui.Branding.Text, p 0, i r3, i r5, i r4, i r6, i 0x14)'

    ${ForEach} $1 1 3 + 1
      GetDlgItem $2 $HWNDPARENT $1
      System::Call 'uxtheme::SetWindowTheme(p r2, w "DarkMode_Explorer", p 0)'
      SetCtlColors $2 "${PINGO_TEXTO}" "${PINGO_BARRA}"
    ${Next}

    CreateFont $PingoFonteBotao "$(^Font)" "$(^FontSize)" 700
    CreateFont $PingoFonteTitulo "$(^Font)" 17 700
    CreateFont $PingoFonteFrase "$(^Font)" 11 600

    ; A faixa roxa fica por cima do botão principal. Um texto comum deixa o clique passar para
    ; o que está atrás, então quem funciona continua sendo o botão do NSIS, com teclado e tudo.
    System::Call 'user32::GetWindowLongW(p $mui.Button.Next, i -16) i .r6'
    IntOp $6 $6 | 0x04000000
    System::Call 'user32::SetWindowLongW(p $mui.Button.Next, i -16, i r6)'
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x44000201, i 0, i 0, i 0, i 0, p $HWNDPARENT, p 0, p 0, p 0) p .s'
    Pop $PingoBotao
    SendMessage $PingoBotao ${WM_SETFONT} $PingoFonteBotao 0
    SetCtlColors $PingoBotao "FFFFFF" "${PINGO_ROXO}"
    System::Store L
  FunctionEnd

  ; Copia o texto e o lugar do botão principal para a faixa roxa; some com ele desligado.
  Function ${UN}PingoBotaoPrincipal
    System::Store S
    System::Call 'user32::IsWindowEnabled(p $mui.Button.Next) i .r1'
    ${If} $1 = 0
      ShowWindow $PingoBotao ${SW_HIDE}
    ${Else}
      System::Call 'user32::GetWindowTextW(p $mui.Button.Next, w .r2, i 200)'
      SendMessage $PingoBotao ${WM_SETTEXT} 0 "STR:$2"
      System::Call '*(i, i, i, i) p .r3'
      System::Call 'user32::GetWindowRect(p $mui.Button.Next, p r3)'
      System::Call 'user32::MapWindowPoints(p 0, p $HWNDPARENT, p r3, i 2)'
      System::Call '*$3(i .r4, i .r5, i .r6, i .r7)'
      System::Free $3
      IntOp $6 $6 - $4
      IntOp $7 $7 - $5
      IntOp $8 $7 / 10
      IntOp $4 $4 + $8
      IntOp $5 $5 + $8
      IntOp $8 $8 * 2
      IntOp $6 $6 - $8
      IntOp $7 $7 - $8
      System::Call 'user32::SetWindowPos(p $PingoBotao, p 0, i r4, i r5, i r6, i r7, i 0x50)'
    ${EndIf}
    System::Store L
  FunctionEnd

  ; Uma caixa de marcar ou bolinha de escolha. O Windows só sabe escrever preto ao lado delas,
  ; então o texto claro vai por cima, e o clique passa para a caixa.
  Function ${UN}PingoCaixa
    System::Store S
    !insertmacro PINGO_ESCURO $PingoCtl
    System::Call 'user32::GetWindowLongW(p $PingoCtl, i -16) i .r1'
    IntOp $1 $1 | 0x04000000
    System::Call 'user32::SetWindowLongW(p $PingoCtl, i -16, i r1)'
    System::Call 'user32::GetParent(p $PingoCtl) p .r9'
    System::Call 'user32::GetWindowTextW(p $PingoCtl, w .r2, i 400)'
    System::Call '*(i, i, i, i) p .r3'
    System::Call 'user32::GetWindowRect(p $PingoCtl, p r3)'
    System::Call 'user32::MapWindowPoints(p 0, p r9, p r3, i 2)'
    System::Call '*$3(i .r4, i .r5, i .r6, i .r7)'
    ; 9 unidades de largura cobrem a caixa em qualquer escala
    System::Call '*$3(i 0, i 0, i 9, i 0)'
    System::Call 'user32::MapDialogRect(p $HWNDPARENT, p r3)'
    System::Call '*$3(i, i, i .r8, i)'
    System::Free $3
    IntOp $4 $4 + $8
    IntOp $6 $6 - $4
    IntOp $7 $7 - $5
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w r2, i 0x54000200, i r4, i r5, i r6, i r7, p r9, p 0, p 0, p 0) p .R1'
    SendMessage $PingoCtl ${WM_GETFONT} 0 0 $R2
    SendMessage $R1 ${WM_SETFONT} $R2 0
    SetCtlColors $R1 "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    System::Call 'user32::SetWindowPos(p R1, p 0, i 0, i 0, i 0, i 0, i 0x13)'
    System::Store L
  FunctionEnd

  ; O painel do Pingo na esquerda da página $PingoPagina, já se mexendo.
  ; $PingoFundo é a imagem parada; $PingoArquivo e $PingoQuadros, a tira.
  Function ${UN}PingoPainel
    System::Store S
    StrCpy $R8 $PingoArquivo
    StrCpy $R9 $PingoQuadros
    System::Call '*(i 0, i 0, i 135, i 0) p .r1'
    System::Call 'user32::MapDialogRect(p $HWNDPARENT, p r1)'
    System::Call '*$1(i, i, i .r2, i)'
    System::Call 'user32::GetClientRect(p $PingoPagina, p r1)'
    System::Call '*$1(i, i, i, i .r3)'
    System::Free $1

    StrCpy $PingoArquivo $PingoFundo
    StrCpy $PingoQuadros 1
    StrCpy $PingoL $2
    StrCpy $PingoA $3
    Call ${UN}PingoRecortar
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x5400000E, i 0, i 0, i r2, i r3, p $PingoPagina, p 0, p 0, p 0) p .r4'
    SendMessage $4 0x172 0 $PingoImagem

    IntOp $5 $2 * ${PINGO_JANELA_X}
    IntOp $5 $5 / ${PINGO_PAINEL_L}
    IntOp $6 $3 * ${PINGO_JANELA_Y}
    IntOp $6 $6 / ${PINGO_PAINEL_A}
    IntOp $PingoL $2 * ${PINGO_JANELA_L}
    IntOp $PingoL $PingoL / ${PINGO_PAINEL_L}
    IntOp $PingoA $3 * ${PINGO_JANELA_A}
    IntOp $PingoA $PingoA / ${PINGO_PAINEL_A}
    StrCpy $PingoArquivo $R8
    StrCpy $PingoQuadros $R9
    Call ${UN}PingoRecortar
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x5400000E, i r5, i r6, i $PingoL, i $PingoA, p $PingoPagina, p 0, p 0, p 0) p .s'
    Pop $PingoTela
    System::Call 'user32::SetWindowPos(p $PingoTela, p 0, i 0, i 0, i 0, i 0, i 0x13)'
    StrCpy $PingoTotal $R9
    StrCpy $PingoVez 0
    System::Store L
    Call ${UN}PingoAnimar
    ${NSD_CreateTimer} ${UN}PingoAnimar 90
  FunctionEnd

  Function ${UN}PingoAnimar
    IntOp $PingoEndereco $PingoVez * 4
    IntOp $PingoEndereco $PingoEndereco + $PingoTira
    System::Call '*$PingoEndereco(p .s)'
    Pop $PingoImagem
    SendMessage $PingoTela 0x172 0 $PingoImagem
    IntOp $PingoVez $PingoVez + 1
    ${If} $PingoVez >= $PingoTotal
      StrCpy $PingoVez 0
    ${EndIf}
  FunctionEnd

  Function ${UN}PingoParar
    ${NSD_KillTimer} ${UN}PingoAnimar
    StrCpy $PingoVez 0
    ${DoWhile} $PingoVez < $PingoTotal
      IntOp $PingoEndereco $PingoVez * 4
      IntOp $PingoEndereco $PingoEndereco + $PingoTira
      System::Call '*$PingoEndereco(p .s)'
      Pop $PingoImagem
      System::Call 'gdi32::DeleteObject(p $PingoImagem)'
      IntOp $PingoVez $PingoVez + 1
    ${Loop}
  FunctionEnd

  ; Página do progresso: o filme em cima, a frase, a barra e o botão dos detalhes.
  ; Quem toca o filme é um controle do próprio Windows, então ele não para enquanto os
  ; arquivos são copiados. $PingoArquivo é o caminho do filme sem o final.
  Function ${UN}PingoProgresso
    System::Store S
    SetCtlColors $mui.InstFilesPage "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    System::Call '*(i, i, i, i) p .r1'
    System::Call 'user32::GetClientRect(p $mui.InstFilesPage, p r1)'
    System::Call '*$1(i, i, i .r2, i .r3)'
    System::Call '*$1(i 0, i 0, i 4, i 8)'
    System::Call 'user32::MapDialogRect(p $HWNDPARENT, p r1)'
    System::Call '*$1(i, i, i, i .r4)' ; 8 unidades: uma linha de texto
    System::Free $1

    IntOp $5 $3 - $4
    IntOp $5 $5 - $4 ; topo do botão de detalhes
    IntOp $6 $5 - $4 ; barra
    IntOp $7 $6 - $4
    IntOp $7 $7 - $4 ; frase
    IntOp $8 $4 * 3
    IntOp $8 $8 / 2
    System::Call 'user32::SetWindowPos(p $mui.InstFilesPage.ShowLogButton, p 0, i 0, i r5, i 0, i 0, i 0x15)'
    IntOp $9 $4 * 5
    IntOp $9 $9 / 8
    System::Call 'user32::SetWindowPos(p $mui.InstFilesPage.ProgressBar, p 0, i 0, i r6, i r2, i r9, i 0x14)'
    System::Call 'user32::SetWindowPos(p $mui.InstFilesPage.Text, p 0, i 0, i r7, i r2, i r8, i 0x14)'
    System::Call 'user32::SetWindowPos(p $mui.InstFilesPage.Log, p 0, i 0, i 0, i r2, i r7, i 0x10)'

    System::Call 'user32::SetWindowLongW(p $mui.InstFilesPage.Text, i -16, i 0x50000081)'
    SendMessage $mui.InstFilesPage.Text ${WM_SETFONT} $PingoFonteFrase 0
    SetCtlColors $mui.InstFilesPage.Text "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    !insertmacro PINGO_ESCURO $mui.InstFilesPage.ShowLogButton
    System::Call 'uxtheme::SetWindowTheme(p $mui.InstFilesPage.Log, w "DarkMode_Explorer", p 0)'

    System::Call 'uxtheme::SetWindowTheme(p $mui.InstFilesPage.ProgressBar, w " ", w " ")'
    System::Call 'user32::SetWindowLongW(p $mui.InstFilesPage.ProgressBar, i -20, i 0)'
    SendMessage $mui.InstFilesPage.ProgressBar 0x409 0 0x00FFCD60
    SendMessage $mui.InstFilesPage.ProgressBar 0x2001 0 0x0050202C
    System::Call 'user32::SetWindowPos(p $mui.InstFilesPage.ProgressBar, p 0, i 0, i 0, i 0, i 0, i 0x37)'

    System::Call '*(i 8, i 0x80) p .r1'
    System::Call 'comctl32::InitCommonControlsEx(p r1)'
    System::Free $1
    ${If} $7 >= 258
      StrCpy $PingoArquivo "$PingoArquivo-grande"
    ${EndIf}
    System::Call 'user32::CreateWindowExW(i 0, w "SysAnimate32", w "", i 0x54000005, i 0, i 0, i r2, i r7, p $mui.InstFilesPage, p 0, p 0, p 0) p .r1'
    SetCtlColors $1 "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    SendMessage $1 0x467 0 "STR:$PingoArquivo.avi"
    System::Store L
    Call ${UN}PingoBotaoPrincipal
  FunctionEnd
!macroend

; ---------------------------------------------------------------------------------------------
; As páginas. São as do modelo, com uma função nossa chamada quando cada uma aparece.

!macroundef MUI_PAGE_WELCOME
!macro MUI_PAGE_WELCOME
  !define MUI_WELCOMEPAGE_TITLE "Oi! Eu sou o Pingo."
  !define MUI_WELCOMEPAGE_TEXT "$PingoFrase"
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PingoBoasVindas
  !define MUI_PAGE_CUSTOMFUNCTION_DESTROYED PingoParar
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_WELCOME
!macroend

!macroundef MUI_PAGE_DIRECTORY
!macro MUI_PAGE_DIRECTORY
  !define MUI_PAGE_HEADER_TEXT "Onde eu vou morar?"
  !define MUI_PAGE_HEADER_SUBTEXT "Essa pasta já está ótima. Mas a casa é sua."
  !define MUI_DIRECTORYPAGE_TEXT_TOP "Vou guardar minhas coisas nesta pasta. Se quiser me mandar para outro canto do computador, clique em Procurar.$\r$\n$\r$\nQuando estiver tudo certo, clique em Instalar."
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PingoPasta
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_DIRECTORY
!macroend

!macroundef MUI_PAGE_INSTFILES
!macro MUI_PAGE_INSTFILES
  !define MUI_PAGE_HEADER_TEXT "Mudança em andamento"
  !define MUI_PAGE_HEADER_SUBTEXT "Pode olhar. Eu trabalho melhor com plateia."
  !define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "Tudo no lugar!"
  !define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "Nenhum pinguim se machucou."
  !define MUI_INSTFILESPAGE_ABORTHEADER_TEXT "Tropecei no caminho"
  !define MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT "Não terminei. Veja os detalhes e tente de novo."
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PingoInstalando
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_INSTFILES
!macroend

!macroundef MUI_PAGE_FINISH
!macro MUI_PAGE_FINISH
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PingoFesta
  !define MUI_PAGE_CUSTOMFUNCTION_DESTROYED PingoParar
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_FINISH

  Function PingoFesta
    SetDetailsPrint none ; a página do progresso ainda está na tela e mostraria estes arquivos
    File "/oname=$PLUGINSDIR\festa.bmp" "${PINGO_IMAGENS}\festa.bmp"
    File "/oname=$PLUGINSDIR\festa-tira.bmp" "${PINGO_IMAGENS}\festa-tira.bmp"
    ShowWindow $mui.FinishPage.Image ${SW_HIDE}
    StrCpy $PingoPagina $mui.FinishPage
    StrCpy $PingoFundo "$PLUGINSDIR\festa.bmp"
    StrCpy $PingoArquivo "$PLUGINSDIR\festa-tira.bmp"
    StrCpy $PingoQuadros ${PINGO_QUADROS_FESTA}
    Call PingoPainel
    !insertmacro PINGO_LUGAR "" $mui.FinishPage.Title 146 22 176 38
    !insertmacro PINGO_LUGAR "" $mui.FinishPage.Text 146 66 172 62
    SendMessage $mui.FinishPage.Title ${WM_SETFONT} $PingoFonteTitulo 0
    ${IfNot} ${RebootFlag}
      !insertmacro PINGO_LUGAR "" $mui.FinishPage.Run 146 136 172 12
      Call PingoCaixa
      !insertmacro PINGO_LUGAR "" $mui.FinishPage.ShowReadme 146 152 172 12
      Call PingoCaixa
    ${EndIf}
    ; Aqui só resta comemorar: os outros dois botões já estavam desligados.
    ShowWindow $mui.Button.Back ${SW_HIDE}
    ShowWindow $mui.Button.Cancel ${SW_HIDE}
    !insertmacro PINGO_PRINCIPAL "" ""
    !insertmacro PINGO_REPINTAR
  FunctionEnd
!macroend

; A confirmação da desinstalação é uma página nossa, inteira, no lugar da do modelo. A caixa de
; apagar os dados e a leitura dela continuam sendo as do modelo (`un.ConfirmShow` e `un.ConfirmLeave`).
!macroundef MUI_UNPAGE_CONFIRM
!macro MUI_UNPAGE_CONFIRM
  !insertmacro MUI_UNSET MUI_PAGE_CUSTOMFUNCTION_PRE
  !insertmacro MUI_UNSET MUI_PAGE_CUSTOMFUNCTION_SHOW
  !insertmacro MUI_UNSET MUI_PAGE_CUSTOMFUNCTION_LEAVE
  !insertmacro MUI_UNPAGE_INIT
  !insertmacro MUI_PAGE_FUNCTION_FULLWINDOW
  !insertmacro PINGO_FUNCOES "un."
  UninstPage custom un.PingoDespedida un.ConfirmLeave

  Function un.PingoDespedida
    Call un.SkipIfPassive
    File "/oname=$PLUGINSDIR\triste.bmp" "${PINGO_IMAGENS}\triste.bmp"
    File "/oname=$PLUGINSDIR\triste-tira.bmp" "${PINGO_IMAGENS}\triste-tira.bmp"
    nsDialogs::Create 1044
    Pop $PingoPagina
    SetCtlColors $PingoPagina "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    StrCpy $PingoFundo "$PLUGINSDIR\triste.bmp"
    StrCpy $PingoArquivo "$PLUGINSDIR\triste-tira.bmp"
    StrCpy $PingoQuadros ${PINGO_QUADROS_TRISTE}
    Call un.PingoPainel

    ${NSD_CreateLabel} 146u 22u 176u 38u "Poxa... você quer que eu vá embora?"
    Pop $0
    SetCtlColors $0 "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    SendMessage $0 ${WM_SETFONT} $PingoFonteTitulo 0
    ${NSD_CreateLabel} 146u 66u 172u 74u "Tudo bem, eu entendo. Tudo na vida tem fim, menos o while (true).$\r$\n$\r$\nSe o clique foi sem querer, aperte Cancelar e a gente finge que nada aconteceu."
    Pop $0
    SetCtlColors $0 "${PINGO_TEXTO}" "${PINGO_PAGINA}"

    Call un.ConfirmShow
    !insertmacro PINGO_LUGAR "un." $DeleteAppDataCheckbox 146 146 172 12
    Call un.PingoCaixa
    ${NSD_CreateLabel} 157u 158u 161u 27u "Suas notas, tarefas e configurações. Sem marcar, elas ficam guardadas para quando eu voltar."
    Pop $0
    SetCtlColors $0 "${PINGO_SUAVE}" "${PINGO_PAGINA}"

    !insertmacro PINGO_PRINCIPAL "un." "&Desinstalar"
    Call un.muiPageLoadFullWindow
    nsDialogs::Show
    Call un.PingoParar
    Call un.muiPageUnloadFullWindow
  FunctionEnd
!macroend

!macroundef MUI_UNPAGE_INSTFILES
!macro MUI_UNPAGE_INSTFILES
  !define MUI_PAGE_HEADER_TEXT "Fazendo as malas"
  !define MUI_PAGE_HEADER_SUBTEXT "Prometo não bater a porta."
  !define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "Fui embora"
  !define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "Obrigado pela companhia e pelos peixes."
  !insertmacro MUI_UNSET MUI_INSTFILESPAGE_ABORTHEADER_TEXT
  !define MUI_INSTFILESPAGE_ABORTHEADER_TEXT "Emperrei na porta"
  !insertmacro MUI_UNSET MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT
  !define MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT "Não consegui sair por completo. Veja os detalhes."
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW un.PingoSaindo
  !define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.PingoBotaoPrincipalPronto
  !insertmacro MUI_UNPAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_INSTFILES

  Function un.PingoSaindo
    File "/oname=$PLUGINSDIR\saindo.avi" "${PINGO_IMAGENS}\saindo.avi"
    File "/oname=$PLUGINSDIR\saindo-grande.avi" "${PINGO_IMAGENS}\saindo-grande.avi"
    StrCpy $PingoArquivo "$PLUGINSDIR\saindo"
    Call un.PingoProgresso
  FunctionEnd

  Function un.PingoBotaoPrincipalPronto
    EnableWindow $mui.Button.Next 1
    Call un.PingoBotaoPrincipal
  FunctionEnd
!macroend

; ---------------------------------------------------------------------------------------------
; Este gancho entra logo antes da página final: aqui as variáveis do modelo já existem.
!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_FINISHPAGE_TITLE "Cheguei! Pode soltar o confete."
  !define MUI_FINISHPAGE_TEXT "A mudança acabou, o café está passado e o canto da sua tela já tem dono.$\r$\n$\r$\nClique em mim com o botão direito para ver tudo o que eu sei fazer."
  !define MUI_FINISHPAGE_RUN_TEXT "Abrir o ${PRODUCTNAME} agora"
  !define MUI_FINISHPAGE_BUTTON "&Valeu!"

  !insertmacro PINGO_FUNCOES ""

  Function PingoAntes
    ; Quem já tem uma versão mais velha começa com "atualizar por cima" marcado: assim nada
    ; é desinstalado no caminho e fica tudo do jeito que a pessoa deixou.
    ReadRegStr $PingoVersao SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $PingoVersao == ""
      StrCpy $PingoTitulo "Oi! Eu sou o Pingo."
      StrCpy $PingoFrase "Vou morar no canto da sua tela. Eu ando, danço, lembro você das coisas e conto piada ruim quando ninguém pediu.$\r$\n$\r$\nA mudança leva menos de um minuto e não precisa de senha de administrador.$\r$\n$\r$\nMinha mochila já está pronta. Bora?"
    ${Else}
      nsis_tauri_utils::SemverCompare "${VERSION}" $PingoVersao
      Pop $ReinstallPageCheck
      ${If} $ReinstallPageCheck = 1
        StrCpy $ReinstallPageCheck 2
        StrCpy $PingoTitulo "Voltei, e com novidade!"
        StrCpy $PingoFrase "Você está com a versão $PingoVersao e eu trouxe a ${VERSION}, novinha.$\r$\n$\r$\nSuas notas, tarefas e configurações ficam como estão. Se eu estiver aberto, fecho rapidinho e volto logo depois.$\r$\n$\r$\nMinha mochila já está pronta. Bora?"
      ${Else}
        StrCpy $ReinstallPageCheck 1
        StrCpy $PingoTitulo "Opa, eu de novo!"
        StrCpy $PingoFrase "A versão $PingoVersao já mora aí no seu computador.$\r$\n$\r$\nNa próxima tela você escolhe o que fazer. Suas notas, tarefas e configurações ficam como estão.$\r$\n$\r$\nBora?"
      ${EndIf}
    ${EndIf}
  FunctionEnd

  Function PingoBoasVindas
    File "/oname=$PLUGINSDIR\boas-vindas-tira.bmp" "${PINGO_IMAGENS}\boas-vindas-tira.bmp"
    Call PingoAntes
    ShowWindow $mui.WelcomePage.Image ${SW_HIDE}
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:$PingoTitulo"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:$PingoFrase"
    StrCpy $PingoPagina $mui.WelcomePage
    StrCpy $PingoFundo "$PLUGINSDIR\modern-wizard.bmp"
    StrCpy $PingoArquivo "$PLUGINSDIR\boas-vindas-tira.bmp"
    StrCpy $PingoQuadros ${PINGO_QUADROS_BOAS_VINDAS}
    Call PingoPainel
    !insertmacro PINGO_LUGAR "" $mui.WelcomePage.Title 146 28 176 22
    !insertmacro PINGO_LUGAR "" $mui.WelcomePage.Text 146 56 172 110
    SendMessage $mui.WelcomePage.Title ${WM_SETFONT} $PingoFonteTitulo 0
    !insertmacro PINGO_PRINCIPAL "" "&Bora!"
    !insertmacro PINGO_REPINTAR
  FunctionEnd

  Function PingoReinstalar
    SetCtlColors $ReinstallDialog "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    SetCtlColors $ReinstallLabel "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    !insertmacro PINGO_LUGAR "" $ReinstallLabel 0 4 300 44
    !insertmacro PINGO_LUGAR "" $ReinstallFirstOption 12 56 280 12
    Call PingoCaixa
    !insertmacro PINGO_LUGAR "" $ReinstallSecondOption 12 74 280 12
    Call PingoCaixa
    !insertmacro PINGO_PRINCIPAL "" "&Continuar"
  FunctionEnd

  Function PingoPasta
    System::Store S
    SetCtlColors $mui.DirectoryPage "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    ShowWindow $mui.DirectoryPage.DirectoryBox ${SW_HIDE}
    SetCtlColors $mui.DirectoryPage.Text "${PINGO_TEXTO}" "${PINGO_PAGINA}"
    SetCtlColors $mui.DirectoryPage.SpaceRequired "${PINGO_SUAVE}" "${PINGO_PAGINA}"
    SetCtlColors $mui.DirectoryPage.SpaceAvailable "${PINGO_SUAVE}" "${PINGO_PAGINA}"
    System::Call 'uxtheme::SetWindowTheme(p $mui.DirectoryPage.Directory, w "DarkMode_CFD", p 0)'
    SetCtlColors $mui.DirectoryPage.Directory "${PINGO_TEXTO}" "${PINGO_CAMPO}"
    !insertmacro PINGO_ESCURO $mui.DirectoryPage.BrowseButton
    !insertmacro PINGO_LUGAR "" $mui.DirectoryPage.Text 0 4 300 44
    !insertmacro PINGO_LUGAR "" $mui.DirectoryPage.Directory 0 60 232 14
    !insertmacro PINGO_LUGAR "" $mui.DirectoryPage.BrowseButton 238 59 62 16
    !insertmacro PINGO_LUGAR "" $mui.DirectoryPage.SpaceRequired 0 86 300 10
    !insertmacro PINGO_LUGAR "" $mui.DirectoryPage.SpaceAvailable 0 98 300 10
    System::Store L
    !insertmacro PINGO_PRINCIPAL "" "&Instalar"
    !insertmacro PINGO_REPINTAR
  FunctionEnd

  Function PingoInstalando
    File "/oname=$PLUGINSDIR\instalando.avi" "${PINGO_IMAGENS}\instalando.avi"
    File "/oname=$PLUGINSDIR\instalando-grande.avi" "${PINGO_IMAGENS}\instalando-grande.avi"
    StrCpy $PingoArquivo "$PLUGINSDIR\instalando"
    Call PingoProgresso
  FunctionEnd
!macroend

; A página "já instalado" é do modelo e não avisa quando aparece. A última coisa que ela faz é
; pôr o foco na primeira opção, então é por ali que a gente entra.
!undef NSD_SetFocus
!define NSD_SetFocus `!insertmacro PINGO_FOCO `
!macro PINGO_FOCO HWND
  !insertmacro __NSD_SetFocus ${HWND}
  !if "${__FUNCTION__}" == "PageReinstall"
    Call PingoReinstalar
  !endif
!macroend

; A conta do tamanho escreve "Size: ... Files: ..." em inglês no lugar da frase. Enquanto ela
; roda a frase some, e volta já com outra.
!include FileFunc.nsh
!undef GetSize
!define GetSize `!insertmacro PINGO_TAMANHO `
!macro PINGO_TAMANHO PASTA OPCOES TAMANHO ARQUIVOS PASTAS
  ${IfNot} ${Silent}
    ShowWindow $mui.InstFilesPage.Text ${SW_HIDE}
  ${EndIf}
  !insertmacro GetSizeCall "${PASTA}" "${OPCOES}" ${TAMANHO} ${ARQUIVOS} ${PASTAS}
  ${IfNot} ${Silent}
    SetDetailsPrint both
    DetailPrint "Pendurando os atalhos na parede..."
    SetDetailsPrint listonly
    ShowWindow $mui.InstFilesPage.Text ${SW_SHOW}
  ${EndIf}
!macroend
