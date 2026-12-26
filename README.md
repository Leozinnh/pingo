<p align="center">
  <img src="docs/imagens/capa.webp" alt="Quatro poses do Pingo sobre a barra de tarefas: andando, sentado, digitando no notebook e comemorando com confetes" width="100%">
</p>

<p align="center">
  <b>Mascote de desktop para Windows, a caminho de virar assistente pessoal.</b><br>
  Um pinguim 3D de moletom roxo, óculos pretos e headset RGB que passeia pela sua tela.
</p>

<p align="center">
  <a href="https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe"><img src="https://img.shields.io/badge/Baixar%20o%20Pingo-para%20Windows-7c3aed?style=for-the-badge&labelColor=4b3a8c" alt="Baixar o Pingo para Windows" height="44"></a><br>
  <sub>Grátis · 78 MB · Windows 10 e 11 (64 bits) · sem senha de administrador · <a href="#instalar">como instalar</a></sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-4b3a8c?style=flat-square" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Tauri-2-4b3a8c?style=flat-square" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-est%C3%A1vel-4b3a8c?style=flat-square" alt="Rust estável">
  <img src="https://img.shields.io/badge/TypeScript-est%C3%BAdio%203D-4b3a8c?style=flat-square" alt="TypeScript no estúdio 3D">
</p>

> [!NOTE]
> O projeto terminou a **fase 4 de 9**. Hoje o Pingo é um mascote que também cuida das suas listas, da sua agenda e das
> suas pausas, que anota o que você pede por voz e que responde o que você tem para fazer. Chat e acesso remoto **ainda não existem**. Veja [o que vem depois](#o-que-vem-depois).

## Conheça o Pingo

<table>
  <tr>
    <td align="center"><img src="docs/imagens/andar.webp" width="200" alt="Pingo andando"><br><b>Andar</b><br>passeia pela tela</td>
    <td align="center"><img src="docs/imagens/parado.webp" width="200" alt="Pingo parado, piscando"><br><b>Parado</b><br>respira, pisca e olha em volta</td>
    <td align="center"><img src="docs/imagens/sentado.webp" width="200" alt="Pingo sentado balançando os pés"><br><b>Sentado</b><br>descansa na barra de tarefas</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/imagens/susto.webp" width="200" alt="Pingo pulando de susto"><br><b>Susto</b><br>quando o mouse chega nele</td>
    <td align="center"><img src="docs/imagens/festa.webp" width="200" alt="Pingo girando entre confetes"><br><b>Festa</b><br>quando você conclui uma tarefa</td>
    <td align="center"><img src="docs/imagens/digitar.webp" width="200" alt="Pingo digitando no notebook"><br><b>Digitar</b><br>quando você está com um editor de código aberto</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/imagens/soco.webp" width="200" alt="Pingo levando um soco de luva de boxe"><br><b>Soco</b><br>quando você clica nele</td>
    <td align="center"><img src="docs/imagens/cafe.webp" width="200" alt="Pingo passando café na cafeteira"><br><b>Café</b><br>no modo programador</td>
    <td align="center"><img src="docs/imagens/hacker.webp" width="200" alt="Pingo de capuz verde, digitando"><br><b>Hacker</b><br>só de mentira</td>
  </tr>
</table>

<p align="center">
  <img src="docs/imagens/roupas.webp" alt="Pingo com gorro de Natal, com chapéu de palha e lenço de festa junina, e com chapéu de aniversário entre confetes" width="720"><br>
  <sub>Natal, festa junina e o seu aniversário: ele troca de roupa sozinho na data.</sub>
</p>

## O que ele já faz

- **Passeia pela tela** no ritmo do monitor, girando o corpo para mudar de direção.
- **Se ajusta ao computador:** reconhece se ele é forte, médio ou fraco e escolhe os quadros por segundo sozinho.
- **Senta na barra de tarefas** quando há espaço para as pernas.
- **Sobe na janela que você está usando:** de vez em quando pula para a borda de cima dela, longe dos botões, e vai
  junto se você a mover. Se você a sacudir, ele despenca e reclama. Minimizada, fechada ou coberta, ele também cai.
- **Leva soco:** clique nele e uma luva de boxe acerta onde você clicou: cabeça, rosto (dos dois lados), barriga ou
  pé. Cada lugar dói de um jeito, e apanhar demais derruba. Ele também leva susto quando o cursor passa por cima.
- **Mexe o bico** quando está falando.
- **Programa junto:** com o VS Code, o Visual Studio ou outro editor aberto, ele pega o notebook. [Veja](#modo-programador).
- **Bagunça a tela quando você sai:** com 12 minutos sem uso, ele apronta. [Veja o que acontece](#quando-você-sai).
- **Conversa:** diz a hora e o dia e, se você ligar, responde perguntas com a DeepSeek. [Veja como ligar](#conversa).
- **Guarda suas listas:** tarefas, compras, desejos e notas, com **Ctrl+Alt+P** ou pelo menu. [Veja como usar](#listas-do-dia-a-dia).
- **Atende por voz:** diga "ei Pingo, adicione nas tarefas…" e ele anota. Vem desligado. [Veja como falar](#ei-pingo).
- **Responde e risca por voz:** "o que eu tenho hoje?", "o que falta comprar?" e "já paguei a luz". [Veja as frases](#perguntar-e-concluir-por-voz).
- **Dá bom dia e boa noite:** de manhã conta o que você tem para hoje; à noite, o que você fez e o que ficou para
  amanhã. [Veja como é](#bom-dia-e-boa-noite).
- **Lembra daqui a pouco:** "ei Pingo, me lembra em 20 minutos de tirar o bolo". [Veja as frases](#ei-pingo).
- **Avisa dos compromissos:** ele mesmo fala, em um balão, na hora ou até um dia antes. [Veja a agenda](#agenda).
- **Pode ser arrastado.** Solto, ele cai sentado e se levanta. Se for de muito alto, fica tonto, com passarinhos em
  volta da cabeça.
- **Passeia entre os monitores:** passa andando de um para o outro e, se um for mais alto ou mais baixo, pula.
- **Some em tela cheia:** com vídeo, jogo ou apresentação no monitor em que está, ele sai da frente e depois volta.
- **Brinca, se você quiser:** solta bolhas, joga bola, lança aviãozinho, corre de você, foge com o ponteiro do mouse e
  conta quase 200 piadas. Vem desligado. [Veja as brincadeiras](#brincadeiras).
- **Inventa o que fazer:** acena, dança, se espreguiça, espirra, toca guitarra, faz malabarismo, tira selfie, estoura
  chiclete e come pizza.
- **Cuida do computador:** avisa quando a memória, o disco ou o processador ficam acima de 90%, e quando sobram menos de
  2 GB livres. Clicar no aviso abre a tela do Windows que ajuda a resolver.
- **Vigia seus sites:** avisa se um sair do ar e quando ele voltar. [Veja a aba PC](#aba-pc).
- **Mostra o que ocupa espaço** no disco, pasta por pasta, sem apagar nada.
- **Guarda os últimos textos copiados**, menos os que parecem senha. Vem desligado.
- **Se veste para a festa:** gorro no Natal, chapéu de palha em junho e chapéu de festa no seu aniversário.
- **Faz comandos úteis:** "ei Pingo, limpa meu cache". Vem desligado. [Veja quais são](#comandos).
- **E comandos de zoeira:** "ei Pingo, abracadabra" e "ei Pingo, hackeie". [Veja o que acontece](#comandos-de-zoeira).
- **Tem um menu com a cara dele**, com o botão direito nele ou pelo ícone ao lado do relógio:
  - passear pela tela, ficar parado ou ficar no cantinho
  - ligar e desligar o Pomodoro
  - cinco tamanhos, do mini ao muito grande
  - **Comandos:** limpar o cache, o DNS, a lixeira, desligar daqui a um tempo, fazer mágica e outros
  - **Brincar agora**, dentro de Comandos: escolha a brincadeira na hora
  - **Ajustes:** brincadeiras, "ei Pingo", voz, bom dia e boa noite, avisos do computador, comandos, modo programador,
    bagunça, conversa, aba PC e abrir junto com o Windows
  - esconder, mostrar ou fechar
- **Lembra dos seus ajustes** na próxima vez que abrir.

### Listas do dia a dia

Aperte **Ctrl+Alt+P** em qualquer programa, ou clique no Pingo com o botão direito e escolha **Minhas listas**. Comece a
digitar, que ele entende:

| Você escreve | Ele entende |
|---|---|
| `pagar luz amanhã` | tarefa para amanhã |
| `reunião sexta !!` | tarefa para sexta, urgente |
| `1,5 kg de carne` | item de compra com quantidade |
| `teclado R$ 350` | desejo com preço |

- **Tarefas:** as de hoje e as atrasadas primeiro, com prazo e prioridade. Arraste para mudar a ordem ou o dia.
- **Compras:** várias listas, como Mercado e Farmácia, e um botão para limpar o que já foi comprado.
- **Desejos:** preço, link, quanto você quer e o total.
- **Notas:** salvas enquanto você digita, com busca e as mais importantes no topo.

Apagou ou concluiu sem querer? **Ctrl+Z** desfaz. Tudo funciona só com o teclado, e **F1** mostra os atalhos.

### Ei Pingo

Ligue **Escutar "ei Pingo"** no menu do botão direito, em **Ajustes**. Na primeira vez ele pede para baixar o que precisa para entender
a fala (190 MB). Depois, fale tudo de uma vez ou chame, espere o balão "Estou ouvindo!" e continue:

| Você fala | Ele anota |
|---|---|
| "Ei Pingo, adicione na lista de tarefas programar um novo site" | tarefa: Programar um novo site |
| "Ei Pingo, coloca leite, pão e café na lista de compras" | três itens de compra |
| "Ei Pingo, marca dentista sexta às 14 horas" | compromisso na agenda, com os avisos de sempre |
| "Ei Pingo, me lembra em 20 minutos de tirar o bolo" | lembrete, com aviso daqui a 20 minutos |
| "Ei Pingo, anota que a impressora nova fica no segundo andar" | nota |

Não precisa falar exatamente assim: ele aceita outros jeitos de pedir e perdoa palavras que o reconhecedor ouviu torto. A
resposta costuma sair poucos segundos depois que você para de falar.

Um balão mostra o que ele anotou, com um botão para **Desfazer**, e ele responde em voz alta. Para ele ficar calado,
desligue **Falar em voz alta** nos ajustes do menu.

- **Seu som não sai do computador** e não é gravado em arquivo. O reconhecimento funciona sem internet.
- Enquanto escuta, o Windows mostra o ícone de microfone em uso. Ele descansa com a tela bloqueada ou depois de 10
  minutos sem ninguém usar o computador, e volta quando você voltar.
- Precisa da fala em português do Windows (Configurações > Hora e idioma > Fala) e de um processador de 2013 em diante.
- Outros programas continuam usando o microfone normalmente, inclusive em chamadas.
- Com fone Bluetooth, o som da música pode piorar enquanto ele escuta: usar o microfone muda o modo do fone.

#### Perguntar e concluir por voz

| Você fala | Ele responde |
|---|---|
| "Ei Pingo, o que eu tenho hoje?" (ou amanhã, sexta, esta semana, semana que vem) | os compromissos, o que vence e o que está atrasado |
| "Ei Pingo, o que está atrasado?" | as tarefas que passaram do prazo |
| "Ei Pingo, quais são as minhas tarefas?" | as tarefas abertas, com o prazo |
| "Ei Pingo, o que falta comprar?" (ou "no mercado") | os itens de cada lista |
| "Ei Pingo, quando é o dentista?" ou "qual é o meu próximo compromisso?" | o dia e a hora |

| Você fala | Ele risca |
|---|---|
| "Ei Pingo, já paguei a luz" | a tarefa "Pagar a luz" |
| "Ei Pingo, terminei o relatório" | a tarefa "Enviar o relatório" |
| "Ei Pingo, já comprei o leite e o café" ou "já comprei tudo da farmácia" | os itens da lista de compras |
| "Ei Pingo, risca o café da lista" | o item |

- **Na dúvida, ele não risca.** Se duas coisas combinam com a frase, ele pergunta qual; se nenhuma combina, diz que não achou.
- **Errou?** Clique em **Desfazer** no balão, que volta para a lista.
- Tudo isso é feito no computador, sem internet e sem a IA.

### Bom dia e boa noite

Na primeira vez que você mexe no computador a cada dia, o Pingo acena e mostra num balão os compromissos de hoje, as tarefas
que vencem e as atrasadas. Se não houver nada, ele diz que o dia está livre.

À noite, a partir das 18h, ele conta o que você concluiu e comprou, o que ficou por fazer e o que já está marcado para amanhã.

- O dia começa às 4h: quem vira a noite trabalhando não ganha bom dia de madrugada.
- Um clique no Pingo fecha o balão. Ele espera se houver vídeo ou jogo em tela cheia.
- Cada um aparece uma vez por dia. Quem ligou o computador já de noite ouve o boa noite só depois de 3 horas.
- Para ouvir de novo, diga "ei Pingo, bom dia" ou "ei Pingo, boa noite".
- Desligue em **Bom dia e boa noite**, nos ajustes do menu.

### Aba PC

Abra pelo menu do botão direito, em **Ajustes > Sites, espaço e roupa…**, ou na última aba das listas.

**Copiados recentes** guarda os 20 últimos textos que você copiou. Clique em um e ele volta para a área de transferência,
pronto para colar. Vem desligado.

- Os textos ficam só na memória: não vão para o disco nem para a internet, e somem quando o Pingo fecha.
- O que parece senha, chave ou cartão fica de fora, e também o que um gerenciador de senhas marca como secreto. Uma senha
  feita só de palavras comuns pode passar; nesse caso, clique no X ao lado dela.

**Vigia de sites** confere até 20 sites a cada 5 minutos. Se um não responder, ele tenta de novo meio minuto depois e só então
avisa. Quando o site volta, avisa também. Se a internet que caiu foi a sua, ele não culpa o site.

**O que ocupa espaço** soma o disco que você escolher e mostra as maiores pastas. Clique para entrar em uma delas ou abri-la no
Explorador de Arquivos. **Ele só olha: não há botão de apagar.**

**Roupa do Pingo** segue o calendário, ou a roupa que você escolher:

| Roupa | Quando ele põe sozinho |
|---|---|
| Gorro de Natal | de 1º de dezembro a 6 de janeiro |
| Chapéu de palha e lenço xadrez | em junho |
| Chapéu de festa | no seu aniversário |

Ele também dá Feliz Natal, brinca na noite de São João e dá os parabéns no seu dia.

Por voz, com o [Ei Pingo](#ei-pingo) ligado: "meus sites estão no ar?" e "meu aniversário é dia 5 de maio".

### Conversa

"Ei Pingo, que horas são?" e "ei Pingo, que dia é hoje?" ele responde sozinho, sem internet. Para perguntar qualquer outra
coisa, abra **Conversar com a IA…** no menu do botão direito, em **Ajustes**, cole uma chave da DeepSeek e ligue. Depois é só
dizer "ei Pingo, por que o céu é azul?". A resposta aparece no balão. Vem desligado.

- **Só o texto do que você disse vai para a DeepSeek** (modelo `deepseek-flash`). Som, listas, agenda e arquivos não vão.
- **A resposta é só texto:** não abre, não apaga e não roda nada.
- **A chave fica neste computador**, trancada pelo Windows, e pode ser apagada na mesma tela.
- A DeepSeek guarda os dados na China e pode usá-los para treinar. Não fale senhas nem dados de clientes, e deixe desligado
  no computador da empresa.
- Cada pergunta gasta um pouco do crédito da sua conta na DeepSeek.

### Modo programador

Com um editor de código à vista (VS Code, Visual Studio, Cursor, os da JetBrains e outros), o Pingo senta com o notebook e
programa junto. De vez em quando ele acha um bug e fica uma fera, tem uma ideia, passa um café na cafeteira, cochila em cima
do teclado, explica o problema para um pato de borracha, procura o erro com uma lupa, manda o deploy de foguete, apaga o
notebook pegando fogo, come pizza ou comemora porque compilou. Desligue em **Programar comigo**, nos ajustes do menu. Ele só
olha o nome do programa aberto, nunca o seu código.

### Brincadeiras

Ligue **Brincar comigo** no menu do botão direito, em **Ajustes**, e ele apronta sozinho quando você para de mexer por alguns
segundos. Para brincar na hora, mesmo com isso desligado, use **Comandos > Brincar agora…** ou peça por voz:

| Você fala | O que acontece |
|---|---|
| "Ei Pingo, vamos brincar" | ele escolhe |
| "Ei Pingo, faz bolhas" | sopra 18 bolhas; estoure passando o mouse |
| "Ei Pingo, joga bola" | rebata com o mouse e não deixe cair três vezes |
| "Ei Pingo, joga um aviãozinho" | pegue o avião de papel, que desvia de você |
| "Ei Pingo, pega-pega" | ele foge do mouse; pegue três vezes |
| "Ei Pingo, toca guitarra", "tira uma selfie" ou "faz malabarismo" | ele se apresenta |

Sozinho, ele também foge com o ponteiro do mouse e empurra a janela, que depois devolve. Mexa o mouse com firmeza para ele
soltar. Se você começar a digitar, a brincadeira acaba. Ele não clica, não digita e não lê o que está nas janelas.

### Quando você sai

Com 12 minutos sem ninguém usar o computador, o Pingo se diverte com a tela, uma brincadeira diferente a cada vez: varre tudo
até apagar, finge que queimou pixels e trincou o monitor, tropeça no fio e deixa a tela preta, desenha com giz, enche a tela de
água e peixes, faz nevar ou pendura enfeites e bandeirinhas.

- **É só um desenho por cima.** Suas janelas continuam lá, e ele some na hora em que você mexe no mouse ou no teclado.
- Não aparece com vídeo, jogo ou apresentação em tela cheia, em chamadas, no descanso do Pomodoro ou com a tela bloqueada.
- Desligue em **Bagunça quando eu saio**, nos ajustes do menu.

### Comandos

Peça por voz ou escolha no menu do botão direito, em **Comandos**. Vêm desligados: na primeira vez, ele pergunta se pode.
Para pedir por voz, ligue antes o [Ei Pingo](#ei-pingo).

#### Comandos úteis

| Você fala | Ele faz |
|---|---|
| "Ei Pingo, limpa meu cache" | mostra quanto dá para liberar e, com seu clique, apaga os arquivos temporários (`%TEMP%`) |
| "Ei Pingo, limpa meu DNS" | com seu clique, roda `ipconfig /flushdns`; o Windows pode pedir permissão |
| "Ei Pingo, esvazia a lixeira" | mostra o que há nela e, com seu clique, esvazia |
| "Ei Pingo, como está o computador?" | conta memória, processador e espaço livre |
| "Ei Pingo, abre o gerenciador de tarefas" | abre |
| "Ei Pingo, bloqueia a tela" | bloqueia, como Windows+L |
| "Ei Pingo, desligue meu computador em 90 minutos" | marca com `shutdown /s /f /t 5400` e avisa quando faltarem 5 minutos e 1 minuto |
| "Ei Pingo, cancela o desligamento" | desmarca, mesmo que tenha sido marcado por fora do Pingo |

- **O que apaga alguma coisa sempre pergunta antes**, em um balão, mesmo pedido por voz.
- Na limpeza do cache ficam os arquivos das últimas 24 horas e os que estão em uso.
- **Para desligar**, vale também "daqui a uma hora e meia" e "às 23h", até 24 horas. O balão tem um botão para cancelar. Com
  menos de 5 minutos, ou sem dizer o tempo, ele pergunta antes.

> [!WARNING]
> O desligamento é forçado: na hora marcada, os programas fecham sem perguntar, e **o que não foi salvo se perde**.

#### Comandos de zoeira

| Você fala | Ele faz |
|---|---|
| "Ei Pingo, abracadabra" | um espetáculo: cartola, três truques e um final com confete, diferente a cada vez |
| "Ei Pingo, hackeie" | veste o capuz, vai para o canto, abre doze terminais de letra verde (`color 0a`) e faz a imagem do monitor falhar, como se tudo estivesse sendo invadido |
| "Ei Pingo, conta uma piada" | conta uma das quase 200 |
| "Ei Pingo, dança" | dança |

- **Os truques:** some com todas as janelas e as traz de volta, fica gigante ou minúsculo, transforma o ponteiro do mouse
  em varinha, desaparece e cai do alto ou se teletransporta em nuvens de fumaça. No fim, tudo volta para o lugar.
- **O hacker é só teatro.** Os textos são inventados: ele não lê arquivos, não envia e não muda nada no computador. Para
  entortar a imagem ele usa uma cópia da tela, que fica só na memória e some no fim. O show acaba sozinho em pouco mais de
  20 segundos, ou na hora, se você apertar qualquer tecla.
- **No PC da empresa, pense duas vezes** antes do hacker: vários terminais abrindo juntos podem assustar o antivírus, o
  pessoal da TI ou quem estiver passando.
- A piada, a dança e as [brincadeiras](#brincadeiras) funcionam mesmo com os comandos desligados.

**Só existem os comandos destas duas tabelas e os da tabela de brincadeiras.** Ele não roda nenhum outro, venha de onde vier o texto.

### Agenda

Na aba **Agenda**, escreva o compromisso de uma vez só:

| Você escreve | Ele entende |
|---|---|
| `dentista sexta 14h` | sexta, às 14h |
| `aniversário da mãe 12/03 todo ano` | o dia todo, repetindo a cada ano |
| `reunião amanhã 9:30 avisar 1h antes` | amanhã, com aviso às 8:30 |

- **Avisos:** na hora, 10 minutos, 1 hora ou 1 dia antes, e dá para marcar mais de um. Se você não escolher, ele avisa
  1 dia antes e, quando há hora marcada, também 1 hora antes.
- **Repetição:** toda semana, todo mês ou todo ano.
- **Calendário do mês:** os dias com compromisso têm uma marca. Clique em um dia para ver só ele.

O aviso aparece no balão do Pingo, mesmo com a agenda fechada. Um clique no Pingo dá o aviso por lido. Com vídeo em tela cheia, tela
bloqueada ou o Pingo escondido, o aviso espera. Se o computador estava desligado, ele avisa ao abrir, até um dia depois.

> [!IMPORTANT]
> O Pingo precisa estar aberto para avisar. Quem instala pelo instalador já o tem abrindo com o Windows; nos
> outros casos, ligue **Abrir com o Windows** no menu do botão direito, em **Ajustes**.

### Pomodoro

Ligue no menu do botão direito quando quiser e desligue quando não quiser. Na aba **Pomodoro** você escolhe os tempos
de foco e de descanso e o que acontece quando o foco termina:

- **Só avisar:** um balão ao lado do Pingo, que não atrapalha a digitação.
- **Obrigar:** uma tela de descanso cobre os monitores até o tempo acabar. Em uma emergência, segure o botão ou Esc por
  5 segundos para sair. Ela espera se houver vídeo, jogo ou apresentação em tela cheia.

> [!IMPORTANT]
> O Pingo só reconhece uma chamada de vídeo se ela estiver em tela cheia. Antes de uma reunião em janela, desligue o
> Pomodoro ou use **Só avisar**.

### Quanto ele pesa

| Medida | Parado | Andando |
|---|---|---|
| Memória privada | 16 MB | 16 MB |
| CPU (do total do computador) | 0,040% | 0,061% |

Medido em um Ryzen 7 5700X, no tamanho mini, por 45 segundos. No tamanho médio são 40 MB de memória. Ao abrir ou trocar
de tamanho, a memória passa de 100 MB por instantes. Digitando com você no modo programador, foram 37 MB e 0,32% de CPU. O
show do hacker, com os doze terminais, chega a cerca de 200 MB por 20 segundos. Escondido por causa de uma tela cheia, ele
não gastou CPU mensurável.

### Quadros por segundo

Ao abrir, o Pingo olha os núcleos, a memória e a velocidade do processador. O resultado aparece no topo do menu.

| Computador | Quadros por segundo |
|---|---|
| Forte | cerca de 60 |
| Médio | 45 a 55 |
| Fraco | cerca de 40 |

O número exato acompanha o monitor, para o movimento sair liso. Se os quadros começarem a atrasar, ele baixa um
nível sozinho, até o mínimo de 30, e volta quando o computador folgar. Com a economia de bateria do Windows ligada,
fica em 40. Parado ele usa bem menos: 20.

## O que vem depois

| Fase | O que entra | Situação |
|:---:|---|---|
| 1 | **Personagem:** modelo 3D e animações | ✅ Pronto |
| 2 | **Mascote na tela:** andar, sentar, susto, festa, arrastar, cair, menu, vários monitores | ✅ Funcionando |
| 3 | **Tarefas, compras, desejos, notas, Pomodoro e agenda**, salvos no próprio computador | ✅ Funcionando |
| 4 | **Convivência:** sentar na janela ativa, abrir com o Windows, instalador, atualização com um clique, "ei Pingo" | ✅ Funcionando |
| 5 | **Chat** com a Claude, por meio de um servidor próprio | Planejado |
| 6 | **Sincronização** entre dois computadores e lembretes | Planejado |
| 7 | **Ações:** abrir programas e arquivos, sempre com confirmação | Planejado |
| 8 | **Arquivos** entre computadores | Planejado |
| 9 | **Acesso remoto próprio:** ver e controlar o outro computador, como no AnyDesk, sem sessão que cai a cada poucos minutos | Planejado |

Avisos no celular também estão em estudo. Nada marcado como planejado existe no programa de hoje.

## Onde ficam os dados

**Tudo é salvo no armazenamento do próprio computador.** Listas, agenda e Pomodoro funcionam sem internet,
sem conta e sem servidor. O que você apaga some da tela, mas ainda fica guardado no arquivo.

| Dado | Onde fica | Situação |
|---|---|---|
| Ajustes (tamanho, onde ele fica) | `%APPDATA%\br.pingo.desktop\ajustes.json` | ✅ Pronto |
| Tarefas, compras, desejos, notas e agenda | `%APPDATA%\br.pingo.desktop\pingo.db` (banco SQLite) | ✅ Pronto |
| Pomodoro: tempos e contagem do dia | `%APPDATA%\br.pingo.desktop\pomodoro.json` | ✅ Pronto |
| Os últimos dias em que ele deu bom dia e boa noite | `%APPDATA%\br.pingo.desktop\bom-dia.json` | ✅ Pronto |
| Sites vigiados | `%APPDATA%\br.pingo.desktop\sites.json` | ✅ Pronto |
| Roupa escolhida e o dia do seu aniversário | `%APPDATA%\br.pingo.desktop\epoca.json` | ✅ Pronto |
| Copiados recentes: só se está ligado, nunca os textos | `%APPDATA%\br.pingo.desktop\copiados.json` | ✅ Pronto |
| "Ei Pingo": ligado ou desligado | `%APPDATA%\br.pingo.desktop\ouvido.json` | ✅ Pronto |
| Conversa: ligada ou não, e a chave da DeepSeek criptografada | `ia.json` e `ia.chave`, em `%APPDATA%\br.pingo.desktop` | ✅ Pronto |
| O que ele baixou para entender a fala (190 MB) | `%LOCALAPPDATA%\br.pingo.desktop\ouvido` | ✅ Pronto |
| Tamanho e lugar da janela das listas | `%APPDATA%\br.pingo.desktop\painel.json` | ✅ Pronto |

> [!WARNING]
> O arquivo das listas não é criptografado. Não guarde senhas nas notas.

Mais adiante, um **servidor próprio** vai compartilhar esses dados entre o PC pessoal e o da empresa (fase 6).
Mesmo com ele, cada computador guarda a sua cópia: sem internet o Pingo continua funcionando e, quando a conexão
volta, os dois se atualizam. Até lá, cada computador tem os seus próprios dados.

## Segurança

**Hoje:** o Pingo não pede conta e só grava os arquivos da tabela acima. O link de um desejo só abre no navegador quando
você clica nele. Ele só usa a internet para quatro coisas, e as duas primeiras não levam dados seus:

- perguntar ao GitHub, uma vez por dia, se há versão nova (só o Pingo instalado) e baixá-la se você aceitar
- baixar o que precisa para entender a fala, se você ligar o "ei Pingo"
- mandar suas perguntas para a DeepSeek, se você ligar a [Conversa](#conversa)
- abrir a primeira página dos sites que você mandou vigiar e, se nenhum responder, uma página da Microsoft, para saber
  se a internet caiu

Os [comandos](#comandos) vêm desligados, são uma lista fechada, e os que apagam ou mudam algo esperam o seu clique. O
"hackeie" só mostra textos inventados.

Tudo o que ele baixa é conferido (SHA-256) antes de ser usado. O microfone nunca é aberto sem você ligar o "ei Pingo".

**Regras já definidas para as próximas fases:**

- A chave da Claude fica só no servidor; o computador nunca a recebe.
- A IA apenas pede uma ação. Quem decide é o programa no computador, com a sua confirmação, para que um texto
  malicioso em um site ou arquivo não consiga autorizar nada.
- Comandos e acesso remoto vêm desligados por padrão no PC da empresa.
- No acesso remoto, só entram aparelhos com login e autorizados antes. Quem está no computador vê um aviso durante
  toda a sessão e pode encerrá-la a qualquer momento.

## Instalar

1. **[Baixe o instalador](https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe)** (`Pingo_x64-setup.exe`, 78 MB).
2. Abra o arquivo. Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e depois em **Executar
   assim mesmo**. O aviso aparece porque o instalador não tem assinatura digital.
3. Siga até o fim. O Pingo aparece na sua tela; clique nele com o botão direito para ver o menu.

As outras versões ficam em [Releases](https://github.com/Leozinnh/pingo/releases). O instalador:

- instala só para o seu usuário, sem pedir senha de administrador
- deixa o Pingo abrindo junto com o Windows (dá para desligar nos ajustes do menu)
- baixa o [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) se o computador ainda não tiver

### Instalar com um Digispark

Dá para gravar um Digispark que, ao ser conectado, baixa e instala a última versão já com o tamanho mini, o "ei Pingo" e
as brincadeiras ligados. Veja [como gravar e usar](tools/digispark/README.md).

### Atualizar

Quando sai uma versão nova, o Pingo avisa em um balão. Clique em **Atualizar** e ele baixa, instala e volta sozinho, com
as mesmas listas e ajustes. Se deixar para depois, a opção **Atualizar o Pingo** fica no menu do botão direito.

### Desinstalar

Pelas Configurações do Windows, em Aplicativos. Suas listas ficam guardadas, a não ser que você marque a opção de apagar
os dados.

## Como rodar a partir do código

**Você vai precisar de:**

- Windows 10 ou 11 com WebView2 (já vem no Windows 11)
- [Node.js](https://nodejs.org) 20.19 ou mais novo da linha 20, ou 22.12 em diante
- [Rust](https://rustup.rs) estável, 1.85 ou mais novo
- [Ferramentas de build do Visual C++](https://visualstudio.microsoft.com/visual-cpp-build-tools/), com a opção
  "Desenvolvimento para desktop com C++"

Todos os comandos deste arquivo são executados na raiz do repositório, no PowerShell.

```powershell
git clone https://github.com/Leozinnh/pingo.git
cd pingo
npm --prefix apps/desktop install
npm --prefix apps/desktop run build
```

A primeira geração leva alguns minutos. Depois, é só abrir:

```powershell
.\apps\desktop\src-tauri\target\release\pingo.exe
```

Aberto assim, sem instalar, ele faz tudo menos o "ei Pingo" e as atualizações.

### Gerar o instalador

```powershell
npm --prefix apps/desktop run instalador
```

O arquivo sai em `instalador\Pingo_x64-setup.exe`, na raiz do projeto. Na primeira vez são baixadas as ferramentas de
instalador do Tauri (cerca de 2,5 MB) e o código do [whisper.cpp](https://github.com/ggml-org/whisper.cpp), que é
compilado para entender a fala.

### Lançar uma versão nova

1. Mude o número da versão (`patch` para um conserto, `minor` para uma novidade) e gere o instalador:

   ```powershell
   npm --prefix apps/desktop version minor --no-git-tag-version
   ```

   ```powershell
   npm --prefix apps/desktop run instalador
   ```

2. Envie o código para o GitHub.
3. No GitHub, em [**Releases > Draft a new release**](https://github.com/Leozinnh/pingo/releases/new), crie a tag com o
   mesmo número (por exemplo, `v0.6.2`), arraste o `instalador\Pingo_x64-setup.exe` sem mudar o nome e publique.

O botão de baixar deste README passa a entregar a versão nova na hora. Em até um dia, cada Pingo instalado percebe a versão nova e oferece a atualização.

## Testar e medir

| Para | Comando |
|---|---|
| Testar o comportamento | `npm --prefix apps/desktop run test` |
| Medir CPU, memória e fluidez por 55 s, com o Pingo aberto (pede Python 3) | `python apps/desktop/scripts/medir.py` |

## Mudar o personagem

O Pingo é modelado em código, com three.js, e transformado em imagens antes de ir para o programa. Por isso não há
3D sendo calculado enquanto ele anda na sua tela.

Para abrir o estúdio e ver o personagem:

```powershell
npm --prefix tools/estudio install
npm --prefix tools/estudio run dev
```

Abra o endereço que aparecer (normalmente http://localhost:5180). A parte 3D da página muda assim que você salva:

| Quero mudar | Arquivo em `tools/estudio/src` |
|---|---|
| Formas, cores, óculos, roupa | `modelo.ts` |
| Movimentos, duração, quadros por segundo | `animacoes.ts` |
| Falar, socos, fumaça, mágica e vassoura | `corpo.ts` |
| Modos hacker e programador | `modos.ts` |
| Dança, guitarra, selfie, pizza e outros gestos | `gestos.ts` |
| Luz, câmera, tamanho | `cena.ts` |

Para levar a mudança ao programa, refaça as imagens (usa o Edge ou o Chrome já instalado) e gere o Pingo de novo:

```powershell
npm --prefix tools/estudio run sprites
npm --prefix tools/estudio run roupas -- natal
npm --prefix tools/estudio run roupas -- junina
npm --prefix tools/estudio run roupas -- aniversario
npm --prefix apps/desktop run build
```

## Estrutura de pastas

```text
pingo/
├─ apps/desktop/        o programa para Windows
│  ├─ src-tauri/src/    código em Rust: janela, comportamento, menu, voz, Pomodoro, agenda e banco
│  ├─ painel/           janela das listas, em TypeScript
│  └─ scripts/          medição de desempenho e preparo do reconhecedor de fala
├─ tools/estudio/       estúdio 3D em TypeScript, que gera as animações
├─ tools/digispark/     placa USB que instala o Pingo
├─ assets/sprites/      animações prontas, usadas pelo programa
├─ assets/roupas/       gorro, chapéus e outras peças, por cima das animações
└─ docs/                documentação e imagens
```

## Documentação

- [Arquitetura, decisões e fases](docs/arquitetura.md)
- [Como o mascote funciona por dentro](docs/arquitetura.md#mascote-fase-2)
- [Formato das animações](docs/arquitetura.md#formato-dos-sprites)
