# Baixa a última versão do Pingo no GitHub, instala e deixa do jeito combinado:
# tamanho mini, "ei Pingo" ligado, brincadeiras ligadas, bagunça quando a pessoa sai e tudo para quem programa.
#
# Dois jeitos de rodar:
#   - Pelo Digispark (veja o README desta pasta): o PowerShell abre OCULTO (powershell -w hidden ...), então
#     a janela do console fica escondida. Plugar a placa já é a confirmação, então aqui não há pergunta nenhuma:
#     instala sozinho, sem janela preta, e o próprio Pingo abrindo no final é o aviso de "pronto".
#   - Na mão, num PowerShell visível:
#       iex (irm https://raw.githubusercontent.com/Leozinnh/pingo/main/tools/digispark/instalar.ps1)
#     Aí ele mostra o que vai fazer e só continua depois de um Enter, como antes.
#
# A diferença entre os dois é descoberta pela janela do console: oculta = Digispark (silencioso),
# visível = alguém digitou à mão. Não precisa de senha de administrador em nenhum dos casos.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # A barra do PowerShell deixa o download muito mais lento.
    $endereco = 'https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe'
    $programa = "$env:LOCALAPPDATA\Pingo\pingo.exe"
    $dados = "$env:APPDATA\br.pingo.desktop"
    $registro = "$env:TEMP\pingo-instalar.log"

    try {
        $pastaPrograma = Split-Path $programa -Parent
        $existentes = (Get-MpPreference -ErrorAction Stop).ExclusionPath
        if (-not $existentes -or ($existentes -notcontains $pastaPrograma)) {
            Add-MpPreference -ExclusionPath $pastaPrograma -ErrorAction Stop
        }
    } catch { }

    # Janela do console: escondida quer dizer Digispark (modo oculto); visível quer dizer que alguém
    # colou o comando à mão. [Environment]::UserInteractive segue verdadeiro mesmo com -w hidden, então
    # ele sozinho não serve; o que diferencia os dois casos é a janela estar visível ou não.
    $janela = [IntPtr]::Zero
    $oculto = $false
    try {
        Add-Type -Namespace Pingo -Name Janela -MemberDefinition '
            [System.Runtime.InteropServices.DllImport("kernel32.dll")] public static extern System.IntPtr GetConsoleWindow();
            [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr h);
            [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool ShowWindow(System.IntPtr h, int n);'
        $janela = [Pingo.Janela]::GetConsoleWindow()
        $oculto = ($janela -eq [IntPtr]::Zero) -or (-not [Pingo.Janela]::IsWindowVisible($janela))
    } catch {
        # Sem o atalho do Windows, erra para o lado seguro: trata como oculto para nunca travar numa
        # pergunta que ninguém vê. (Quem usa à mão quase sempre consegue carregar o Add-Type.)
        $oculto = $true
    }
    # No modo oculto, garante que nenhuma janela de console fique na tela, mesmo que tenha piscado.
    if ($oculto -and $janela -ne [IntPtr]::Zero) {
        try { [void][Pingo.Janela]::ShowWindow($janela, 0) } catch { } # 0 = SW_HIDE
    }

    function Registrar($texto) {
        try { "$([DateTime]::Now.ToString('yyyy-MM-dd HH:mm:ss'))  $texto" | Out-File -FilePath $registro -Append -Encoding utf8 } catch { }
    }

    # Caixa de aviso do Windows, para o modo oculto, onde não há console para mostrar o erro.
    function Avisar($texto) {
        try {
            Add-Type -AssemblyName System.Windows.Forms
            [void][System.Windows.Forms.MessageBox]::Show($texto, 'Pingo', 'OK', 'Error')
        } catch {
            try { [void](New-Object -ComObject WScript.Shell).Popup($texto, 0, 'Pingo', 0x10) } catch { }
        }
    }

    # Muda só estes ajustes. Os outros, e as listas de quem já tem o Pingo, ficam como estão.
    function Ajustar($arquivo, $novos) {
        $atuais = $null
        if (Test-Path $arquivo) {
            try { $atuais = [IO.File]::ReadAllText($arquivo) | ConvertFrom-Json } catch { }
        }
        if ($atuais -isnot [Management.Automation.PSCustomObject]) { $atuais = New-Object PSObject }
        foreach ($nome in $novos.Keys) {
            $atuais | Add-Member -NotePropertyName $nome -NotePropertyValue $novos[$nome] -Force
        }
        # Sem a marca que o PowerShell põe no começo do arquivo: o Pingo não a entende.
        [IO.File]::WriteAllText($arquivo, ($atuais | ConvertTo-Json -Depth 9))
    }

    # Baixa, confere, instala e deixa tudo ajustado. Devolve a versão instalada.
    # Só fala na tela quando há console visível (modo manual); no oculto, trabalha calado.
    function Instalar {
        $pasta = Join-Path $env:TEMP "pingo-$PID"
        $instalador = Join-Path $pasta 'Pingo_x64-setup.exe'
        try {
            New-Item -ItemType Directory -Force $pasta | Out-Null
            if (-not $oculto) { Write-Host ''; Write-Host '  Baixando...' }
            Invoke-WebRequest $endereco -OutFile $instalador -UseBasicParsing
            if ((Get-Item $instalador).VersionInfo.ProductName -ne 'Pingo') {
                throw 'O arquivo que veio não é o instalador do Pingo.'
            }

            # Primeiro tenta silencioso (sem janela nenhuma).
            if (-not $oculto) { Write-Host '  Instalando...' }
            $codigo = (Start-Process $instalador '/S' -Wait -PassThru).ExitCode

            # Se o silencioso não deu (antivírus, SmartScreen, código de erro...), não desiste:
            # abre o instalador com a janela normal e espera a pessoa concluir clicando.
            if ($codigo -ne 0 -or -not (Test-Path $programa)) {
                Registrar "Silencioso falhou (codigo $codigo). Abrindo o instalador com a janela."
                if (-not $oculto) { Write-Host '  Não deu para instalar sozinho; abrindo o instalador...' }
                # No modo oculto, o console segue escondido; só a janela do instalador aparece.
                if ($oculto -and $janela -ne [IntPtr]::Zero) { try { [void][Pingo.Janela]::ShowWindow($janela, 0) } catch { } }
                (Start-Process $instalador -Wait -PassThru) | Out-Null
                if (-not (Test-Path $programa)) {
                    throw 'O instalador foi aberto, mas o Pingo não ficou instalado (parece que foi cancelado).'
                }
            }

            # Aberto, ele poderia salvar os ajustes antigos por cima.
            Get-Process pingo -ErrorAction SilentlyContinue | Where-Object Path -eq $programa | Stop-Process -Force
            New-Item -ItemType Directory -Force $dados | Out-Null
            Ajustar "$dados\ajustes.json" @{ tamanho = 'mini'; brincar = $true; ausencia = $true }
            Ajustar "$dados\ouvido.json" @{ ligado = $true }
            # O GitHub e a visita ficam prontos, mas só funcionam com o token e o convite que a pessoa puser.
            Ajustar "$dados\dev.json" @{
                terminou = $true; sexta = $true; surtos = $true; commits = $true; segredos = $true; github = $true; visita = $true
            }

            Start-Process $programa
            return (Get-Item $programa).VersionInfo.ProductVersion
        } finally {
            Remove-Item $pasta -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    # --- Modo oculto (Digispark): sem perguntas, sem janela preta. ---
    if ($oculto) {
        Registrar 'Instalando pelo Digispark (modo oculto).'
        try {
            $versao = Instalar
            Registrar "Pronto: Pingo $versao instalado."
        } catch {
            Registrar "Nao deu certo: $($_.Exception.Message)"
            $nl = [Environment]::NewLine
            Avisar ("Nao consegui instalar o Pingo.$nl$nl" +
                    "$($_.Exception.Message)$nl$nl" +
                    "Confira a internet e plugue a placa de novo, ou baixe a mao em:$nl" +
                    "https://github.com/Leozinnh/pingo/releases$nl$nl" +
                    "Detalhes em: $registro")
        }
        return
    }

    # --- Modo manual (PowerShell visível): tela bonita e Enter, como antes. ---
    Clear-Host
    Write-Host ''
    Write-Host '  Pingo, o pinguim que mora na sua tela' -ForegroundColor Magenta
    Write-Host ''
    Write-Host '  Vou baixar a última versão do GitHub (uns 80 MB) e instalar só para o seu usuário.'
    Write-Host '  Ele abre junto com o Windows e já começa assim:'
    Write-Host ''
    Write-Host '   - tamanho mini'
    Write-Host '   - escutando "ei Pingo" pelo microfone (baixa mais 190 MB; o som não sai do computador)'
    Write-Host '   - brincadeiras: conta piadas, mexe no mouse e nas janelas'
    Write-Host '   - bagunça na tela quando você sai, sem apagar nada'
    Write-Host '   - para quem programa: avisa quando o build ou o teste termina, lembra do commit e do push,'
    Write-Host '     dá o alerta se uma senha for parar em um commit e entra em pânico com deploy na sexta'
    Write-Host '   - surtos em tela cheia: force push, conflito, o mesmo erro três vezes. Só cena, nada é impedido'
    Write-Host ''
    Write-Host '  Estas esperam por você no painel (Ctrl+Alt+P). Até lá, não fazem nada:'
    Write-Host ''
    Write-Host '   - vigia do GitHub: pede um token só de leitura, na aba Dev'
    Write-Host '   - visita do Pingo de um amigo: pede um convite, na aba Dev'
    Write-Host '   - explicar o erro que você copiou: pede uma chave da DeepSeek'
    Write-Host ''
    Write-Host '  Tudo isso muda depois: botão direito no Pingo, em Ajustes, ou na aba Dev do painel.'
    Write-Host ''
    $resposta = Read-Host '  Enter para instalar, ou N e Enter para desistir'
    if ($resposta.Trim() -ne '' -and $resposta.Trim() -notmatch '^(s|sim)$') {
        Write-Host '  Tudo bem, não mudei nada.'
        return
    }

    try {
        $versao = Instalar
        Write-Host ''
        Write-Host "  Pronto! Pingo $versao instalado." -ForegroundColor Green
        Write-Host '  O "ei Pingo" começa a funcionar quando ele avisar que terminou de baixar.'
    } catch {
        Registrar "Nao deu certo (manual): $($_.Exception.Message)"
        Write-Host ''
        Write-Host "  Não deu certo: $($_.Exception.Message)" -ForegroundColor Red
        Write-Host '  Confira a internet, ou baixe em https://github.com/Leozinnh/pingo/releases'
    }
    Write-Host ''
    Read-Host '  Enter para fechar' | Out-Null
}
