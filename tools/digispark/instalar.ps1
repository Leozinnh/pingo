# Baixa a última versão do Pingo no GitHub, instala e deixa do jeito combinado:
# tamanho mini, "ei Pingo" ligado, brincadeiras ligadas, bagunça quando a pessoa sai e tudo para quem programa.
#
# Quem chama é o Digispark (veja o README desta pasta). Na mão, no PowerShell:
#   iex (irm https://raw.githubusercontent.com/Leozinnh/pingo/main/tools/digispark/instalar.ps1)
#
# Nada acontece antes de a pessoa apertar Enter, e não precisa de senha de administrador.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # A barra do PowerShell deixa o download muito mais lento.
    $endereco = 'https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe'
    $programa = "$env:LOCALAPPDATA\Pingo\pingo.exe"
    $dados = "$env:APPDATA\br.pingo.desktop"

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

    $pasta = Join-Path $env:TEMP "pingo-$PID"
    $instalador = Join-Path $pasta 'Pingo_x64-setup.exe'
    try {
        New-Item -ItemType Directory -Force $pasta | Out-Null
        Write-Host ''
        Write-Host '  Baixando...'
        Invoke-WebRequest $endereco -OutFile $instalador -UseBasicParsing
        if ((Get-Item $instalador).VersionInfo.ProductName -ne 'Pingo') {
            throw 'O arquivo que veio não é o instalador do Pingo.'
        }

        Write-Host '  Instalando...'
        $codigo = (Start-Process $instalador '/S' -Wait -PassThru).ExitCode
        if ($codigo -ne 0 -or -not (Test-Path $programa)) { throw "O instalador parou com o código $codigo." }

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
        $versao = (Get-Item $programa).VersionInfo.ProductVersion
        Write-Host ''
        Write-Host "  Pronto! Pingo $versao instalado. Pode tirar o Digispark." -ForegroundColor Green
        Write-Host '  O "ei Pingo" começa a funcionar quando ele avisar que terminou de baixar.'
    } catch {
        Write-Host ''
        Write-Host "  Não deu certo: $($_.Exception.Message)" -ForegroundColor Red
        Write-Host '  Confira a internet, ou baixe em https://github.com/Leozinnh/pingo/releases'
    } finally {
        Remove-Item $pasta -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host ''
    Read-Host '  Enter para fechar' | Out-Null
}
