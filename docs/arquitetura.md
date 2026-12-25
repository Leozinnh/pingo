# Arquitetura do Pingo

## Decisões

| Decisão | Motivo |
|---|---|
| Mascote em janela nativa do Windows, em Rust | O WebView2 ocuparia memória o dia todo, e há relatos de fundo preto em janelas transparentes do Tauri (issues 15947 e 16341) |
| Tauri 2 + TypeScript para chat, confirmações e ajustes | O WebView2 só abre quando for necessário |
| Sprites pré-renderizados | Nada de 3D em tempo real no app |
| LEDs em imagem separada | O app escolhe a cor na hora; o RGB gira sem precisar de mais quadros |
| Versões direita e esquerda | Espelhar inverteria a estampa `</>` |
| Dados salvos primeiro no próprio PC | Funciona sem internet e sem servidor; o servidor, depois, só compartilha entre os PCs |
| Chave da Claude só no servidor | O aparelho nunca a recebe |
| Chave da DeepSeek no PC, criptografada, por enquanto | Escolha do usuário até existir servidor; depois ela vai para lá |
| A IA pede, o Rust do aparelho decide | Texto malicioso em site ou arquivo não consegue confirmar uma ação |

## Fases

1. **Personagem:** modelo refinado e sprites
2. **Mascote na tela:** janela, andar, susto, clique, arrastar, bandeja, vários monitores, sumir em tela cheia
3. **Agenda, tarefas, compras, desejos e notas:** painel do Pingo, salvo no próprio PC, sem IA nem servidor
4. **Convivência:** sentar na janela ativa, instalador
5. **Chat:** servidor, login e conversa com a Claude, que também cria e consulta tudo da fase 3
6. **Sincronização:** mesmos dados nos dois PCs, lembretes com o Agendador de Tarefas
7. **Ações:** abrir programas, arquivos e PowerShell, com confirmação
8. **Arquivos entre PCs**
9. **Acesso remoto próprio:** ver a tela e usar mouse e teclado do outro PC

### Acesso remoto (fase 9)

Substitui o AnyDesk, que hoje derruba a sessão do usuário a cada poucos minutos. Depende do login e de um servidor pequeno
(começo da fase 5), não do chat nem da sincronização. O plano completo, com etapas, segurança e limites, está em
[acesso-remoto.md](acesso-remoto.md). Só o teste inicial (etapa 0) foi feito.

### Painel (fase 3)

Ctrl+Alt+P, de qualquer programa, ou **Minhas listas** no menu abrem o painel nas tarefas, com o cursor pronto para
digitar. O clique no Pingo não abre nada: é um soco. São sete abas, uma para cada coisa, com Ctrl+1 a 7:

- **Tarefas:** Hoje (com as atrasadas) e Todas, em grupos por dia; prioridade; concluídas recolhidas. O campo entende a
  data no texto ("pagar luz amanhã", "sexta", "25/12") e `!` ou `!!`, mostra o que entendeu e deixa recusar. O que é criado
  em Hoje já nasce com a data de hoje. Arrastar para outro grupo muda o dia
- **Agenda:** os próximos compromissos em grupos por dia e o calendário do mês, com uma marca nos dias que têm algo. Clicar
  em um dia mostra só ele, e o que for criado entra ali. O campo entende dia, hora, repetição e avisos ("dentista sexta 14h",
  "aniversário da mãe 12/03 todo ano", "reunião amanhã 9:30 avisar 1h antes")
- **Compras:** várias listas; entende "2 leite", "leite 2x" e "1,5 kg de carne"; limpar comprados
- **Desejos:** preço, link e o quanto se quer, com o total; os realizados ficam em uma gaveta
- **Notas:** a primeira linha é o título; busca sem ligar para acentos, fixar no topo, salvamento automático
- **Pomodoro**
- **Conversa:** liga a DeepSeek e guarda a chave

A linha de luz sob as abas mostra o quanto do dia, ou da lista de compras, já foi feito. Tudo funciona só com o teclado; F1
mostra os atalhos e liga ou desliga o Ctrl+Alt+P. O que se apaga ou conclui volta com Ctrl+Z.

| Arquivo | Papel |
|---|---|
| `src-tauri/src/painel.rs` | A janela, que só existe aberta; lembra tamanho e posição em `painel.json` |
| `src-tauri/src/atalho.rs` | O Ctrl+Alt+P, em uma linha de execução própria |
| `src-tauri/src/banco.rs` | O SQLite: tabelas, migrações, gravar, apagar e restaurar |
| `src-tauri/src/listas.rs` | Os comandos que a tela chama |
| `src-tauri/src/agenda.rs` | A linha de execução que dorme até o próximo aviso da agenda |
| `src-tauri/src/agenda/contas.rs` | Quando avisar e o que dizer. Recebe a hora de fora, por isso é testado sem esperar |
| `painel/src/main.ts`, `casca.ts`, `avisos.ts`, `ajuda.ts` | Abas, linha de luz, recados com desfazer e a tela de atalhos |
| `painel/src/abas/` | Uma tela por arquivo, que exporta `titulo` e `montar(onde)`, com o que fazer ao sair |
| `painel/src/listas/dados.ts` | As listas na memória e a fila de gravação |
| `painel/src/listas/lista.ts`, `campo.ts` | A lista (teclado, edição no lugar, arraste) e o campo de criar |
| `painel/src/listas/mes.ts`, `repeticao.ts` | O calendário do mês; em que dias um compromisso acontece, com as mesmas contas de `contas.rs` |
| `painel/src/listas/leitura.ts` | Entende datas, horas, quantidades, preços e links; testado em `painel/testes` |
| `painel/src/tema.css`, `listas.css` | Cores e casca; as listas, tudo dentro de `.listas` |

- **Dados:** SQLite em `%APPDATA%\br.pingo.desktop\pingo.db`, com WAL. Cada registro tem identificador único, criado em,
  alterado em e apagado em. Apagar só marca, para a sincronização da fase 6 não exigir refazer nada. Mudanças de formato
  entram em `MIGRACOES`, pelo `user_version`.
- **Nada some em silêncio:** a tela muda na hora e a gravação vai para uma fila. Se falhar, um aviso fica na tela, a fila
  espera, e a janela não fecha sem perguntar.
- **Permissões:** a janela só chama os comandos declarados em `build.rs`, `capabilities/painel.json` e `main.rs`. Um comando
  novo precisa entrar nos três, ou é recusado. O texto da pessoa só entra na tela como texto, e links só abrem com um
  clique e se forem http ou https.
- **Avisos da agenda:** quem avisa é o Pingo, no balão, mesmo com o painel fechado. Podem ser vários: na hora, 10 minutos,
  1 hora e 1 dia antes. O padrão é 1 dia antes e, com hora marcada, também 1 hora antes. Os de dia todo saem às 9h.
  - A linha de execução dorme até o próximo aviso, no máximo 1 minuto por vez, por causa da suspensão e de mudanças no
    relógio. Sem nada marcado, dorme até algo ser salvo. O banco só é aberto quando algo muda ou para anotar o que já foi
    avisado (`avisado_ate`), que é o que impede um aviso de se repetir quando o Pingo é reaberto.
  - O balão fica 30 segundos ou até o clique no Pingo, que dá o aviso por lido. Ele não recebe o teclado. Com o Pingo escondido, algo em
    tela cheia ou o PC bloqueado, o aviso espera. Também espera o balão do Pomodoro e a tela de descanso: é um de cada vez.
  - Aviso perdido com o PC desligado sai na próxima abertura, até 1 dia depois do compromisso ("Era hoje às 14h: ...").
    Vários juntos viram um balão só.
  - Dia 31 em mês curto vale o último dia do mês, e 29/02 em ano comum vale 28/02.
- **Testar sem mexer nos dados de verdade:** abrir com a variável `PINGO_DADOS` valendo outra pasta.

O chat ganha uma aba na fase 5. O menu ganha também falar ou ficar mudo, junto com a voz.

### Avisos no celular (a confirmar com o usuário)

O aplicativo gratuito ntfy recebe notificações enviadas por um POST. Ele aceita agendar a entrega com até 3 dias de
antecedência, então o aviso chega mesmo com o PC desligado. O nome do canal funciona como senha e deve ser difícil de
adivinhar. Fica desligado até o usuário ativar, porque o texto do aviso sai do PC. Pode ter servidor próprio depois.

### Comandos

Comandos e acesso remoto ficam desligados por padrão no PC da empresa.

Os comandos já existem, em `src-tauri/src/comandos/`, e vêm desligados em qualquer computador:

- **Lista fechada:** cache, DNS, lixeira, bloquear a tela, Gerenciador de Tarefas, resumo do computador, desligar e cancelar o
  desligamento; de zoeira, abracadabra e hackear; e, só do Pingo, piada, dança e as brincadeiras. A frase falada só escolhe um
  deles (`painel/src/listas/comando.ts`) e precisa ser o pedido inteiro: "limpa o cache do cliente" não vale. Erros comuns do
  reconhecedor são aceitos por semelhança de som, com um limite alto para não rodar o que não foi pedido.
- **Confirmação:** cache, lixeira e DNS dizem o que vão fazer e esperam um clique no balão. A voz não confirma.
- **Cache (`faxina.rs`):** apaga de `%TEMP%` só o que foi criado e mudado há mais de 24 horas, pula o que está em uso e
  nunca segue atalhos de pasta. Se `%TEMP%` não apontar para uma pasta temporária, não faz nada.
- **DNS:** roda `ipconfig /flushdns`. Há versões do Windows que só aceitam de um administrador; nelas a permissão é pedida
  pelo próprio Windows.
- **Desligar (`desligar.rs`, `painel/src/listas/desligar.ts`):** quem conta o tempo é o Windows, com `shutdown /s /f /t N`, então vale
  mesmo se o Pingo fechar. Se sobrar qualquer palavra que ele não entendeu, não é um pedido. Com 5 minutos ou mais, marca
  direto e mostra o botão Cancelar; com menos, ou sem tempo, espera um clique. Lembra a 5 minutos e a 1 minuto do fim.
- **Abracadabra (`magica.rs`):** abertura com a cartola, três de cinco truques, sem repetir até saírem todos, e um final com
  confete (`ausencia::festa`). Cada truque devolve tudo no fim. As janelas
  são guardadas e devolvidas pelo próprio Windows. Mexer no mouse interrompe o truque da varinha. Na versão de
  desenvolvimento, `PINGO_TRUQUE` de 0 a 4 escolhe o truque.
- **Hackear (`hacker.rs`, `hacker/cenas.rs`):** doze `cmd` no terminal clássico (`conhost`). O Pingo fica calado, de capuz, no canto
  e com o balão verde (`Tema::Hacker`). Em cada um roda o próprio
  Pingo, com `--terminal N`, que só escreve textos inventados; os endereços são da faixa reservada para exemplos
  (192.0.2.x). Um evento do Windows avisa todos quando uma tecla é apertada em qualquer um. Os terminais ficam por cima das outras
  janelas até o fim.
- **Falhas na tela (`ausencia/falhas.rs`):** rasgos, blocos, cores separadas e perda de sinal durante o "hackeie". Elas precisam de
  uma cópia da tela, que fica só na memória, é refeita a cada falha e some no fim. Nada pisca a tela inteira depressa, por
  causa da epilepsia fotossensível.
- **Piada, dança e brincadeiras** só mexem com o Pingo, por isso valem mesmo com os comandos desligados.

## Metas do mascote sem chat

Memória abaixo de 100 MB (definido pelo usuário); CPU abaixo de 1% parado e até 3% andando. Medir a partir da fase 2.

## Mascote (fase 2)

Código em `apps/desktop/src-tauri/src`:

| Arquivo | Papel |
|---|---|
| `mascote/estado.rs` | O comportamento: parado, andando, girando, sentado, susto, festa, arrastado, caindo, tonto. Não conhece o Windows, por isso é testado sem tela |
| `mascote/fichas.rs` | Lê o `sprites.json` |
| `mascote/sprites.rs` | Abre os WebP em outra linha de execução, reduz para o tamanho em uso e pinta os LEDs |
| `mascote/ritmo.rs` | Mede o computador e escolhe os quadros por segundo |
| `mascote/tela.rs` | A memória de imagem das janelas transparentes |
| `mascote/tela_cheia.rs` | Percebe vídeo, jogo ou apresentação em tela cheia |
| `mascote/janela.rs` | A janela transparente e o mouse |
| `mascote/brincadeiras.rs` | Escolhe quando e como ele brinca, sem nada de Windows |
| `mascote/pega_pega.rs` | O pega-pega: para onde fugir e quando acaba |
| `ausencia/brinquedos.rs` | As bolhas, a bola e o aviãozinho, desenhados por cima da tela |
| `mascote/estado/brincando.rs` | Os movimentos do corpo nas brincadeiras |
| `mascote/estado/atos.rs` | O que ele encena: socos, fumaça, mágica e os papéis de hacker e programador |
| `mascote/programador.rs` | Percebe um editor de código aberto, só pelo nome do programa |
| `ausencia.rs`, `ausencia/` | A bagunça na tela depois de 12 minutos sem uso, e o confete da mágica |
| `mascote/estado/poleiro.rs` | Subir, sentar, acompanhar e cair da janela ativa |
| `mascote/janelas.rs` | Diz ao mascote onde está a borda da janela ativa e se ela está à vista |
| `mascote/maos.rs` | Mexe no ponteiro e nas janelas, a pedido de `brincadeiras` |
| `mascote/balao.rs` | O balão de fala, que não recebe cliques nem o teclado |
| `mascote/piadas.rs` | O que ele fala |
| `mascote/menu.rs` | O painel do botão direito e do ícone, desenhado por nós, com as páginas Comandos e Ajustes |
| `mascote/ajustes.rs` | Salva modo, tamanho e as chaves do menu em `ajustes.json` |
| `saude.rs`, `saude/contas.rs` | Mede memória, processador e discos, e decide quando avisar |
| `mascote/roupas.rs` | As roupas de época, coladas por cima dos quadros |
| `epoca.rs` | Decide a roupa pelo calendário e guarda o aniversário |
| `copiados.rs` | Os últimos textos copiados, só na memória |
| `sites.rs` | Vigia os sites da pessoa |
| `espaco.rs` | Soma as pastas de um disco |
| `bandeja.rs` | Ícone ao lado do relógio; clicar abre o menu |
| `inicio.rs` | Liga e desliga a abertura junto com o Windows |

- **Movimento liso:** andando, ele acompanha as atualizações do monitor (`DwmFlush`), em pixels inteiros. Em um PC
  forte são 60 passos por segundo em um monitor de 60 Hz e 55 em um de 165 Hz.
- **Força do computador:** núcleos, memória e um teste de poucos milissegundos dão uma nota de 0 a 6: até 2 é fraco (40 FPS),
  3 e 4 é médio (50), 5 ou mais é forte (60). Se mais de 10% dos quadros atrasarem, ele baixa um nível, até 30. Quando
  o valor não divide as atualizações do monitor, alterna: 40 FPS em 60 Hz são 1, 2, 1, 2 atualizações. Para ver como fica
  em outro PC, abrir com a variável `PINGO_PC` valendo `fraco`, `medio` ou `forte`.
- **Arraste e queda:** ele fica preso pelo ponto clicado. O que vale é a altura da queda na tela, igual para
  todos os tamanhos dele: até 70% da maior queda possível ele cai sentado e se levanta em pouco mais de 1 s; acima
  disso fica tonto, com os passarinhos; acima de 90%, por mais tempo.
- **Vários monitores:** no modo passear, em uma de cada quatro saídas ele vai para um monitor vizinho. Com o mesmo chão
  e a mesma escala, atravessa andando. Senão, vai até a beirada e pula, e muda de tamanho ao pousar. Se o monitor em que
  ele está for desligado, volta para o mais próximo.
- **Tela cheia:** a cada meio segundo ele vê, em cada monitor, qual é a janela da frente que o ocupa. Se ela cobre até
  a barra de tarefas e não está só maximizada, ele some dali e não passeia para lá até ela sair.
- **Brincadeiras:** desligadas por padrão. A primeira é com o ponteiro, até 1 minuto e meio depois de abrir; depois, uma a cada 2 a 6
  minutos, em qualquer modo, só com
  3 segundos a 3 minutos sem uso do mouse e do teclado e sem nada em tela cheia. Ele foge com o ponteiro por até 600 pixels
  e empurra a janela por até 120, inclusive maximizada, e a devolve ao lugar. Clique, digitação, menu ou arraste encerram
  na hora. Janelas encaixadas, do sistema ou abertas como administrador ficam de fora.
- **Brinquedos:** bolhas, bola e avião vivem em uma janela transparente que deixa os cliques passarem; o jogo só lê a posição
  do ponteiro. Quatro teclas seguidas, tela cheia, bloqueio ou o Pingo escondido encerram. Pedidos pelo menu ou por voz valem
  mesmo com as brincadeiras desligadas. É um brinquedo de cada vez.
- **Soco:** o ponto do clique, medido na altura dele, escolhe entre cabeça, rosto (de cada lado), barriga e pé. Golpes seguidos
  recomeçam a animação e, somando muitos, ele cai tonto.
- **Papéis:** `Papel::Programador` entra com um editor à vista (conferido a cada 5 segundos) e sorteia os atos;
  `Papel::Hacker` só existe durante o show. As folhas grandes só são abertas quando vão ser usadas.
- **Bagunça por ausência:** uma janela transparente por cima de tudo, que não recebe cliques nem o teclado e não lê a tela.
  Some no primeiro sinal de uso. Não começa com tela cheia, tela bloqueada, chamada, vídeo ou descanso do Pomodoro. Na versão
  de desenvolvimento, `PINGO_AUSENCIA=giz:10` mostra a cena `giz` por 10 segundos, e `espera:20` troca os 12 minutos por 20 segundos.
- **Aviso do computador:** mede a cada 5 segundos e avisa se a média de 20 segundos passar de 90%, ou se sobrarem menos de
  2 GB em um disco. Só repete se melhorar e piorar de novo, ou como lembrete a cada 3 horas. Nos primeiros 3 minutos
  depois de ligar só vale o aviso de espaço. "Disco" é o quanto ele está ocupado trabalhando, como no Gerenciador.
- **Sentar na janela ativa:** por sorteio, no modo passear ou, com as brincadeiras ligadas, em qualquer modo. Ele procura a janela da frente a cada meio segundo e pula
  para a metade direita da borda de cima, longe dos botões. Sentado nela, lê a posição a cada quadro para ir junto.
  Minimizada, maximizada, fechada, coberta naquele ponto ou sacudida (120 pixels em 0,12 s), ele cai, sem ficar tonto. Solto com o mouse acima dela,
  também pousa. Só lê a posição da janela, nunca o conteúdo.
- **Sem virada brusca:** o corpo gira por quadros próprios, e toda troca de ação se dissolve em 0,12 s (0,05 s no giro).
- Parado ou sentado, são só 20 quadros por segundo. Escondido, ele não gasta CPU.
- As imagens ficam compactadas (QOI) na memória, com limite de 48 MB. Passando disso, sai a usada há mais tempo.
- O chão é a borda de cima da barra de tarefas. Sem espaço para as pernas abaixo dela, ele não senta.

## Pomodoro

Fica em `src-tauri/src/pomodoro/`. As regras estão em `ciclo.rs`, sem nada do Windows e testadas com um relógio falso.

- **Sempre começa desligado.** Liga e desliga no menu do botão direito ou na aba. Os tempos e a contagem do dia ficam em
  `pomodoro.json`, na pasta de dados.
- **Relógio:** conta o tempo de verdade, inclusive com o computador suspenso. Tela bloqueada ou suspensão que dure o
  descanso inteiro vale como descanso e começa um foco novo. Se durar menos, o foco continua de onde parou.
- **Só avisar:** um balão nativo ao lado dele, que não pega o teclado. Com ele escondido, o balão sai no canto da tela.
- **Obrigar:** a tela de descanso é outro processo do mesmo programa (`--descanso`), sem navegador, e só existe durante o
  descanso. Ela some se o tempo acabar, se o Pingo fechar ou ficar 10 s sem responder, e por um limite próprio de
  tempo. Segurar o botão ou Esc por 5 s sempre sai. Não há ganchos de teclado nem mudança no Windows.
- **Tela cheia:** com vídeo, jogo ou apresentação em qualquer monitor, a tela de descanso espera.
- **Para testar** (só na versão de desenvolvimento): `PINGO_PRESSA=20` acelera o relógio (e o tempo entre as brincadeiras) e `PINGO_DESCANSO=pequeno` abre
  a tela de descanso em uma janela pequena.

## Instalador

O arquivo final vai para `instalador/Pingo_x64-setup.exe` (`scripts/entregar.mjs`), sempre com esse nome, porque o README aponta
para `releases/latest/download/Pingo_x64-setup.exe`.

`npm --prefix apps/desktop run instalador` gera um instalador NSIS em português, só para o usuário atual, sem
administrador. A configuração está em `bundle`, no `tauri.conf.json`; o `build` comum não gera instalador.

O reconhecedor de fala só entra no instalador: `scripts/ouvido.mjs` baixa o whisper.cpp numa edição fixa e o compila em
um único arquivo, e `tauri.instalador.json` o coloca ao lado do `pingo.exe`. Assim, `cargo build` não depende dele.

- **Versão:** vale a do `package.json`, que o `tauri.conf.json` lê.
- **Abrir com o Windows:** `instalador/ganchos.nsh` liga na primeira instalação; atualizar respeita o que a pessoa
  escolheu. Sem instalador, começa desligado. É o valor `Pingo` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
  O nome precisa ser igual ao `productName`, porque o desinstalador apaga esse valor por ele.
- **Dados:** ficam ao desinstalar, a não ser que a pessoa marque a opção de apagar.
- **Assinatura:** não há, então o SmartScreen pode avisar.

### Atualização

`novidade.rs` pergunta à API do GitHub qual é a última Release, um minuto depois de abrir e uma vez por dia. Só o Pingo
instalado faz isso (ele procura o `uninstall.exe` ao lado). Ele só aceita um `…x64-setup.exe` publicado no próprio
repositório, e confere o tamanho e o SHA-256 que o GitHub informa. Depois do clique, baixa para
`%LOCALAPPDATA%`, roda o instalador com `/P /R /UPDATE` e sai; o instalador troca o programa e o abre de novo.

Quem controla a conta do GitHub controla o que é instalado: ela precisa de verificação em duas etapas. Uma assinatura
própria pode vir depois.

## Voz

### Ouvir (`src/ouvido/`)

Desligado por padrão. Tudo acontece no computador, e nenhum som vai para o disco.

| Passo | Onde | Como |
|---|---|---|
| Receber o som | `microfone.rs` | WASAPI em modo compartilhado, 16 kHz mono; sai da frente se outro programa pedir o microfone só para ele |
| Perceber "ei Pingo" | `chamado.rs` | reconhecedor do Windows (SAPI) com uma gramática só dessas frases |
| Saber quando a pessoa terminou | `fala.rs` | volume contra o ruído da sala; guarda os últimos segundos na memória. A transcrição começa já na primeira pausa e, se a pessoa continuar, é refeita |
| Transformar em texto | `transcricao.rs` | `whisper-cli` em um processo que só vive durante a frase |
| Entender e gravar | `painel/src/listas/comando.ts` | as mesmas regras de leitura do painel, em uma janela escondida |
| Responder o que há nas listas | `painel/src/listas/perguntas.ts` | só vale a frase inteira; faz também o texto do bom dia |
| Riscar o que a pessoa já fez | `painel/src/listas/concluir.ts` | procura nas listas pelas palavras e pelo som (`som.ts`); na dúvida, pergunta em vez de riscar |

- O modelo `ggml-small-q5_1` (190 MB) é baixado quando a pessoa liga a escuta. Ele ocupa cerca de 700 MB de memória por
  uns 3 segundos a cada pedido; escutando, só o reconhecedor do Windows fica carregado.
- O que a pessoa disse só vira registro nas listas: nenhuma frase executa comando, abre programa ou envia algo.
- O `whisper-cli` recebe um manifesto (`instalador/utf8.manifest`) para ler os argumentos em UTF-8. Sem ele, os acentos da
  dica chegariam quebrados e poderiam estragar a transcrição.
- Na versão de desenvolvimento, `PINGO_GRAVACAO` com um WAV de 16 kHz mono faz as vezes do microfone.
- Microfone aberto impede o PC de dormir. Por isso ele o fecha com a tela bloqueada ou após 10 minutos sem uso.

### Falar (`src/voz.rs`)

Frases curtas gravadas antes, em `src-tauri/sons`, embutidas no programa e tocadas pelo Windows. Depois de um pedido por
voz ele fala até o fim antes de voltar a escutar, para não ouvir a si mesmo. A voz é a "Faísca", de
`docs/voz/rodada3.html`, criada com o Qwen3-TTS a partir de uma descrição, sem imitar a voz de ninguém. As falas novas
são geradas como continuação do áudio aprovado, para a voz não mudar.

### Bom dia e boa noite (`src/bomdia.rs`)

Confere a cada 15 segundos se a pessoa mexeu no computador e se ela já viu o resumo de hoje; o dia começa às 4h. O texto vem
da mesma janela escondida que entende a voz, mesmo com o "ei Pingo" desligado. Agenda e avisos do computador falam antes.
O boa noite usa o mesmo caminho a partir das 18h, pelo menos 3 horas depois do bom dia.

### Aba PC (`painel/src/abas/pc.ts`)

Pergunta o estado a cada 2 segundos, só com a aba à vista.

- **Copiados:** uma janela só de mensagens recebe o aviso do Windows (`AddClipboardFormatListener`), então não há consulta
  repetida. Os textos ficam na memória; `copiados.json` guarda apenas se está ligado.
- **Sites:** até 5 pedidos juntos, a cada 5 minutos. Uma falha só vale se repetir 30 segundos depois. Se todos falharem, uma
  página conhecida diz se a internet caiu.
- **Espaço:** quatro threads de prioridade baixa somam o disco. Não segue atalhos do sistema de arquivos e não abre o que está
  só na nuvem. O módulo não tem função que apague ou mova.
- **Roupas:** `assets/roupas/<roupa>.bin` guarda só as peças de cada quadro, recortadas no estúdio com o corpo escondendo o que
  fica atrás. O mascote cola a peça ao abrir a animação; depois disso, desenhar custa o mesmo.

### Conversar (`src/ia.rs`)

Hora e data são respondidas no próprio painel escondido, sem internet. O que não é pedido nenhum, dito depois do nome dele, vai
para a DeepSeek (`deepseek-flash`, sem o modo de raciocínio) se a pessoa tiver ligado a aba **Conversa**.

- Vai só a frase. A resposta volta como texto para o balão e nunca passa pelo entendedor de comandos.
- A chave é criptografada com a DPAPI, presa ao usuário do Windows. A tela só fica sabendo se há uma chave, nunca qual é.
- Na versão de desenvolvimento vale também a `DEEPSEEK_API_KEY` do `.env`, que o Git ignora. A versão final não o procura.

A conversa com a Claude, pelo servidor, fica para a fase 5.

## Formato dos sprites

Em `assets/sprites`, no dobro do tamanho exibido a 100%, cada animação tem `nome.webp` (LEDs apagados) e
`nome.led.webp` (preto, com um grupo de LEDs em cada canal R, G e B). Cor final:

    base + led.R x cor1 + led.G x cor2 + led.B x cor3

`sprites.json` traz, em pixels a 100%:

- `ancora`: ponto do quadro preso ao chão, à borda da janela ou ao mouse
- `avancoPorCiclo`: quanto a janela anda por ciclo de passos, para o pé não patinar
