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
2. **Mascote na tela:** janela, andar, susto, clique, arrastar, bandeja
3. **Agenda, tarefas, compras, desejos e notas:** painel do Pingo, salvo no próprio PC, sem IA nem servidor
4. **Convivência:** sentar na janela ativa, sumir em tela cheia, vários monitores, instalador
5. **Chat:** servidor, login e conversa com a Claude, que também cria e consulta tudo da fase 3
6. **Sincronização:** mesmos dados nos dois PCs, lembretes com o Agendador de Tarefas
7. **Ações:** abrir programas, arquivos e PowerShell, com confirmação
8. **Arquivos entre PCs**

### Painel (fase 3)

Clicar no Pingo faz ele comemorar e abre um painel com quatro abas. O chat vira a quinta aba na fase 5.

- **Tarefas:** criar, concluir, editar, apagar; prazo e prioridade opcionais; filtros "hoje" e "todas"
- **Agenda:** data, hora opcional e aviso antecipado (ex.: "Virada do ano", 31/12, avisar um dia antes); repetir todo ano
- **Compras e desejos:** várias listas (mercado, farmácia...); item com quantidade; marcar como comprado e limpar os comprados
- **Notas:** vários blocos de texto, com busca e salvamento automático

O botão direito no Pingo ganha atalhos: nova tarefa, item de compra, desejo, nota e compromisso. O menu ganha
também falar ou ficar mudo, junto com a voz.

Os dados ficam em um banco SQLite no próprio PC (`%APPDATA%\br.pingo.desktop\pingo.db`). Cada registro já nasce com identificador único, data de alteração e
marca de apagado, para a sincronização da fase 6 não exigir refazer nada.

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
| `mascote/estado.rs` | O comportamento: parado, andando, girando, sentado, susto, festa, arrastado, caindo. Não conhece o Windows, por isso é testado sem tela |
| `mascote/fichas.rs` | Lê o `sprites.json` |
| `mascote/sprites.rs` | Abre os WebP em outra linha de execução, reduz para o tamanho em uso e pinta os LEDs |
| `mascote/janela.rs` | A janela transparente, o mouse e o ritmo dos quadros |
| `mascote/menu.rs` | O menu do botão direito e do ícone |
| `mascote/ajustes.rs` | Salva modo e tamanho em `ajustes.json` |
| `bandeja.rs` | Ícone ao lado do relógio; clicar abre o menu |

- **Movimento liso:** andando, ele acompanha as atualizações do monitor (`DwmFlush`), sempre com passos do mesmo
  número de pixels. Em um monitor de 60 Hz são 60 passos por segundo; em um de 165 Hz, cerca de 55.
- **Sem virada brusca:** o corpo gira por quadros próprios, e toda troca de ação se dissolve em 0,12 s (0,05 s no giro).
- Parado ou sentado, são só 20 quadros por segundo. Escondido, ele não gasta CPU.
- As imagens ficam compactadas (QOI) na memória, com limite de 32 MB. Passando disso, sai a usada há mais tempo.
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
