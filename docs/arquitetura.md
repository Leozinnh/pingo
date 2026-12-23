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

Substitui o AnyDesk, que hoje derruba a sessão do usuário a cada poucos minutos. Fica por último porque depende do
servidor, do login (fase 5) e da ligação entre os dois PCs (fases 6 e 8). Plano, a validar com um teste pequeno:

- **Imagem:** captura da tela pelo próprio Windows e vídeo comprimido pela placa de vídeo, para não pesar no PC fraco.
- **Conexão:** direta entre os dois PCs, criptografada (WebRTC). O servidor só apresenta um ao outro e, quando a rede
  não deixa, repassa os dados. Sem limite de tempo, e se a internet oscilar a sessão volta sozinha.
- **Controle:** mouse, teclado e área de transferência, com escolha de monitor e um modo "só olhar".
- **Segurança:** desligado por padrão; só aparelhos com login e autorizados antes; aviso visível durante toda a sessão,
  com botão de encerrar; registro de quem entrou e quando.
- **Limite conhecido:** a tela de bloqueio e as janelas de administrador só respondem a um serviço instalado no Windows.
  Decidir se vale a pena quando chegar a hora.
- **PC da empresa:** ligar só com a autorização de quem cuida dos computadores de lá.

### Painel (fase 3)

Clicar no Pingo faz ele comemorar e abre o painel nas tarefas, com o cursor pronto para digitar. Ctrl+Alt+P faz o mesmo
de qualquer programa. São cinco abas, uma para cada coisa, com Ctrl+1 a 5:

- **Tarefas:** Hoje (com as atrasadas) e Todas, em grupos por dia; prioridade; concluídas recolhidas. O campo entende a
  data no texto ("pagar luz amanhã", "sexta", "25/12") e `!` ou `!!`, mostra o que entendeu e deixa recusar. O que é criado
  em Hoje já nasce com a data de hoje. Arrastar para outro grupo muda o dia
- **Compras:** várias listas; entende "2 leite", "leite 2x" e "1,5 kg de carne"; limpar comprados
- **Desejos:** preço, link e o quanto se quer, com o total; os realizados ficam em uma gaveta
- **Notas:** a primeira linha é o título; busca sem ligar para acentos, fixar no topo, salvamento automático
- **Pomodoro**

A linha de luz sob as abas mostra o quanto do dia, ou da lista de compras, já foi feito. Tudo funciona só com o teclado; F1
mostra os atalhos e liga ou desliga o Ctrl+Alt+P. O que se apaga ou conclui volta com Ctrl+Z.

| Arquivo | Papel |
|---|---|
| `src-tauri/src/painel.rs` | A janela, que só existe aberta; lembra tamanho e posição em `painel.json` |
| `src-tauri/src/atalho.rs` | O Ctrl+Alt+P, em uma linha de execução própria |
| `src-tauri/src/banco.rs` | O SQLite: tabelas, migrações, gravar, apagar e restaurar |
| `src-tauri/src/listas.rs` | Os comandos que a tela chama |
| `painel/src/main.ts`, `casca.ts`, `avisos.ts`, `ajuda.ts` | Abas, linha de luz, recados com desfazer e a tela de atalhos |
| `painel/src/abas/` | Uma tela por arquivo, que exporta `titulo` e `montar(onde)`, com o que fazer ao sair |
| `painel/src/listas/dados.ts` | As listas na memória e a fila de gravação |
| `painel/src/listas/lista.ts`, `campo.ts` | A lista (teclado, edição no lugar, arraste) e o campo de criar |
| `painel/src/listas/leitura.ts` | Entende datas, quantidades, preços e links; testado em `painel/testes` |
| `painel/src/tema.css`, `listas.css` | Cores e casca; as listas, tudo dentro de `.listas` |

- **Dados:** SQLite em `%APPDATA%\br.pingo.desktop\pingo.db`, com WAL. Cada registro tem identificador único, criado em,
  alterado em e apagado em. Apagar só marca, para a sincronização da fase 6 não exigir refazer nada. Mudanças de formato
  entram em `MIGRACOES`, pelo `user_version`.
- **Nada some em silêncio:** a tela muda na hora e a gravação vai para uma fila. Se falhar, um aviso fica na tela, a fila
  espera, e a janela não fecha sem perguntar.
- **Permissões:** a janela só chama os comandos declarados em `build.rs`, `capabilities/painel.json` e `main.rs`. Um comando
  novo precisa entrar nos três, ou é recusado. O texto da pessoa só entra na tela como texto, e links só abrem com um
  clique e se forem http ou https.
- **Testar sem mexer nos dados de verdade:** abrir com a variável `PINGO_DADOS` valendo outra pasta.

A **agenda** fica para depois: data, hora opcional e aviso antecipado (ex.: "Virada do ano", 31/12, avisar um dia antes);
repetir todo ano. O chat ganha uma aba na fase 5. O menu ganha também falar ou ficar mudo, junto com a voz.

### Avisos no celular (a confirmar com o usuário)

O aplicativo gratuito ntfy recebe notificações enviadas por um POST. Ele aceita agendar a entrega com até 3 dias de
antecedência, então o aviso chega mesmo com o PC desligado. O nome do canal funciona como senha e deve ser difícil de
adivinhar. Fica desligado até o usuário ativar, porque o texto do aviso sai do PC. Pode ter servidor próprio depois.

### Comandos

Comandos e acesso remoto ficam desligados por padrão no PC da empresa.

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
| `mascote/estado/brincando.rs` | Os movimentos do corpo nas brincadeiras |
| `mascote/maos.rs` | Mexe no ponteiro e nas janelas, a pedido de `brincadeiras` |
| `mascote/balao.rs` | O balão de fala, que não recebe cliques nem o teclado |
| `mascote/piadas.rs` | O que ele fala |
| `mascote/menu.rs` | O painel do botão direito e do ícone, desenhado por nós |
| `mascote/ajustes.rs` | Salva modo, tamanho e se ele brinca em `ajustes.json` |
| `bandeja.rs` | Ícone ao lado do relógio; clicar abre o menu |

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
- **Brincadeiras:** desligadas por padrão. Uma a cada 3 a 9 minutos, só com 3 segundos a 3 minutos sem uso do mouse e do
  teclado e sem nada em tela cheia. O ponteiro desce uns 34 pixels e a janela anda no máximo 10, voltando ao lugar. Clique,
  digitação, menu ou arraste encerram na hora. Janelas maximizadas, encaixadas, do sistema ou abertas como administrador
  ficam de fora.
- **Sem virada brusca:** o corpo gira por quadros próprios, e toda troca de ação se dissolve em 0,12 s (0,05 s no giro).
- Parado ou sentado, são só 20 quadros por segundo. Escondido, ele não gasta CPU.
- As imagens ficam compactadas (QOI) na memória, com limite de 48 MB. Passando disso, sai a usada há mais tempo.
- O chão é a borda de cima da barra de tarefas. Sem espaço para as pernas abaixo dela, ele não senta.

## Voz

Prévia em `docs/voz/previa.html`. Plano, a confirmar com o usuário:

- **Fase 3:** frases fixas gravadas antes e embutidas no app ("Adicionado na lista de tarefas!"), com botão de
  mudo. O nome do item aparece no balão.
- **Fase 5:** conversa por voz segurando um botão ou tecla; o servidor transcreve e gera a fala.
- **Depois, opcional:** palavra de ativação ("Ei, Pingo"), só no PC de casa, pois deixa o microfone sempre aberto.

## Formato dos sprites

Em `assets/sprites`, no dobro do tamanho exibido a 100%, cada animação tem `nome.webp` (LEDs apagados) e
`nome.led.webp` (preto, com um grupo de LEDs em cada canal R, G e B). Cor final:

    base + led.R x cor1 + led.G x cor2 + led.B x cor3

`sprites.json` traz, em pixels a 100%:

- `ancora`: ponto do quadro preso ao chão, à borda da janela ou ao mouse
- `avancoPorCiclo`: quanto a janela anda por ciclo de passos, para o pé não patinar
