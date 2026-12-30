<p align="center">
  <img src="docs/imagens/capa.webp" alt="Quatro poses do Pingo sobre a barra de tarefas: andando, sentado, digitando no notebook e comemorando com confetes" width="100%">
</p>

<p align="center">
  <b>Mascote de desktop para Windows, a caminho de virar assistente pessoal.</b><br>
  Um pinguim 3D de moletom roxo, óculos pretos e headset RGB que passeia pela sua tela.
</p>

<p align="center">
  <a href="https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe"><img src="https://img.shields.io/badge/Baixar%20o%20Pingo-para%20Windows-7c3aed?style=for-the-badge&labelColor=4b3a8c" alt="Baixar o Pingo para Windows" height="44"></a><br>
  <sub>Grátis · 89 MB · Windows 10 e 11 (64 bits) · sem senha de administrador · <a href="#instalar">como instalar</a></sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-4b3a8c?style=flat-square" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Tauri-2-4b3a8c?style=flat-square" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-est%C3%A1vel-4b3a8c?style=flat-square" alt="Rust estável">
  <img src="https://img.shields.io/badge/TypeScript-est%C3%BAdio%203D-4b3a8c?style=flat-square" alt="TypeScript no estúdio 3D">
</p>

> [!NOTE]
> O projeto terminou a **fase 4 de 9**. Hoje o Pingo é um mascote que também cuida das suas listas, da sua agenda e das
> suas pausas, que anota o que você pede por voz e que faz companhia [a quem programa](#para-quem-programa). Chat com a
> Claude e acesso remoto **ainda não existem**. Veja [o que vem depois](#o-que-vem-depois).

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
  <img src="docs/imagens/roupas.webp" alt="Oito roupas do Pingo: fantasia de Réveillon, gorro de Natal, cocar e máscara de Carnaval, orelhas de coelho da Páscoa, chapéu de palha de festa junina, crachá de programador, chapéu de bruxa de Halloween e chapéu de aniversário" width="720"><br>
  <sub>São oito roupas, e ele troca sozinho na data certa: Réveillon, Natal, Carnaval, Páscoa, festa junina, Dia do Programador, Halloween e o seu aniversário.</sub>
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
- **Ajuda quem programa:** avisa quando o build termina, diz quem está na porta 3000, lembra do commit, segura a chave
  que ia vazar, vigia o seu GitHub e monta o texto da daily. [Veja tudo](#para-quem-programa).
- **Entra em pânico se você fizer deploy na sexta.** Com sirene. [Veja a cena](#deploy-na-sexta-feira).
- **Surta em tela cheia** com force push na main, conflito de merge, o mesmo erro pela terceira vez e outros dramas da
  profissão. [Veja todos](#surtos-em-tela-cheia).
- **Visita os amigos:** manda o seu Pingo à tela de outra pessoa com um recado. [Veja como](#visita).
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
- **Brinca, se você quiser:** solta bolhas, joga bola, lança aviãozinho, corre de você, pesca e chuta o ponteiro do
  mouse, surfa e pula numa janela, dá uma cabeçada nela e conta quase 200 piadas. Vem desligado.
  [Veja as brincadeiras](#brincadeiras).
- **Inventa o que fazer:** acena, dança, se espreguiça, espirra, toca guitarra, faz malabarismo, tira selfie, estoura
  chiclete e come pizza.
- **Cuida do computador:** avisa quando a memória, o disco ou o processador ficam acima de 90%, e quando sobram menos de
  2 GB livres. Clicar no aviso abre a tela do Windows que ajuda a resolver.
- **Vigia seus sites:** avisa se um sair do ar e quando ele voltar. [Veja a aba PC](#aba-pc).
- **Mostra o que ocupa espaço** no disco, pasta por pasta, sem apagar nada.
- **Guarda os últimos textos copiados**, menos os que parecem senha. Vem desligado.
- **Se veste para a festa:** tem oito roupas e troca sozinho na data, do gorro de Natal ao chapéu de aniversário,
  passando por Réveillon, Carnaval, Páscoa, festa junina, Dia do Programador e Halloween. [Veja todas](#aba-pc).
- **Faz comandos úteis:** "ei Pingo, limpa meu cache". Vem desligado. [Veja quais são](#comandos).
- **E comandos de zoeira:** "ei Pingo, abracadabra" e "ei Pingo, hackeie". [Veja o que acontece](#comandos-de-zoeira).
- **Tem um menu com a cara dele**, com o botão direito nele ou pelo ícone ao lado do relógio:
  - passear pela tela, ficar parado ou ficar no cantinho
  - ligar e desligar o Pomodoro
  - **Criar nota:** escreva um recado sem abrir o painel e escolha se ele vai para a área de trabalho
  - cinco tamanhos, do mini ao muito grande
  - **Comandos:** limpar o cache, o DNS, a lixeira, desligar daqui a um tempo, fazer mágica e outros
  - **Brincar agora**, dentro de Comandos: escolha a brincadeira na hora
  - **Ajustes:** brincadeiras, "ei Pingo", voz, bom dia e boa noite, avisos do computador, comandos, modo programador,
    bagunça, conversa, aba PC, aba Dev e abrir junto com o Windows
  - esconder, mostrar ou fechar
- **Lembra dos seus ajustes** na próxima vez que abrir.

### Listas do dia a dia

<p align="center">
  <img src="docs/imagens/painel.webp" alt="O painel do Pingo em três abas, Tarefas, Agenda e PC, com a barra lateral roxa e o Pingo em pé no alto, dizendo uma frase" width="100%">
</p>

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
- **Notas:** salvas enquanto você digita, com busca e as mais importantes no topo. Cada uma pode virar um
  [post-it na tela](#notas-e-post-its), em seis cores.

Apagou ou concluiu sem querer? **Ctrl+Z** desfaz. Tudo funciona só com o teclado, e **F1** mostra os atalhos.

#### Notas e post-its

<p align="center">
  <img src="docs/imagens/postits.webp" alt="Seis post-its coloridos do Pingo, em amarelo, rosa, verde, azul, laranja e roxo, com recados escritos à mão e a barrinha de cores e de fixar que aparece ao passar o mouse" width="640">
</p>

Toda nota começa guardada só no app. Quando quiser, abra a nota e escolha, nos botões acima do texto, onde ela fica:

| Onde | O que acontece |
|---|---|
| **Só no app** | fica guardada na aba Notas, como sempre |
| **Área de trabalho** | vira um post-it atrás das janelas, junto dos ícones; some quando você abre um programa por cima e reaparece ao mostrar a área de trabalho |
| **Fixa na tela** | vira um post-it sempre por cima de tudo, à mão o tempo todo |

- **Atalho:** botão direito no Pingo → **Criar nota**. Escreva, escolha se vai para a área de trabalho e aperte Enter.
- **Seis cores de papel:** amarelo, rosa, verde, azul, laranja e roxo.
- **Arraste** o post-it para onde quiser e **puxe o canto** para mudar o tamanho. Ele lembra do lugar e do tamanho na
  próxima vez que abrir.
- O texto é o mesmo em todo lugar: escreva no painel ou no próprio post-it, que os dois andam juntos na hora. A primeira
  linha vira o título.
- O post-it fixo na tela **sai da frente** de vídeos, jogos e apresentações em tela cheia, e volta depois.
- É uma nota de verdade, não um lembrete: o texto fica no [arquivo das listas](#onde-ficam-os-dados), sem senha, por favor.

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

Abra pelo menu do botão direito, em **Ajustes > Sites, espaço e roupa…**, ou na aba **PC** das listas.

**Copiados recentes** guarda os 20 últimos textos que você copiou. Clique em um e ele volta para a área de transferência,
pronto para colar. Vem desligado.

- Os textos ficam só na memória: não vão para o disco nem para a internet, e somem quando o Pingo fecha.
- O que parece senha, chave ou cartão fica de fora, e também o que um gerenciador de senhas marca como secreto. Uma senha
  feita só de palavras comuns pode passar; nesse caso, clique no X ao lado dela.

**Vigia de sites** confere até 20 sites a cada 5 minutos. Se um não responder, ele tenta de novo meio minuto depois e só então
avisa. Quando o site volta, avisa também. Se a internet que caiu foi a sua, ele não culpa o site.

**O que ocupa espaço** soma o disco que você escolher e mostra as maiores pastas. Clique para entrar em uma delas ou abri-la no
Explorador de Arquivos. **Ele só olha: não há botão de apagar.**

**Roupa do Pingo** segue o calendário, com oito roupas, ou a que você escolher (inclusive nenhuma):

| Roupa | Quando ele veste sozinho |
|---|---|
| Fantasia de Réveillon, com estrelas, fogos e uma taça de espumante | de 28 de dezembro a 2 de janeiro |
| Gorro vermelho de Natal | de 1º a 27 de dezembro |
| Cocar de plumas e máscara de Carnaval | nos dias de Carnaval, da sexta-feira à Quarta-feira de Cinzas |
| Orelhas de coelho da Páscoa | da Quinta-feira Santa ao domingo de Páscoa |
| Chapéu de palha e lenço xadrez de festa junina | em junho |
| Crachá de programador e o patinho de borracha | no Dia do Programador (13 de setembro, ou 12 em ano bissexto) |
| Chapéu de bruxa e uma abóbora de Halloween | de 25 a 31 de outubro |
| Chapéu de aniversário | no dia que você marcar |

As datas de Carnaval e Páscoa mudam a cada ano, e ele faz essa conta sozinho. O Dia do Programador é sempre o 256º dia
do ano. Se duas caírem no mesmo dia, o seu aniversário ganha de todas.

Em cada festa ele comemora uma vez: dá Feliz Natal e Feliz Ano Novo, brinca na noite de São João, deseja Feliz Páscoa,
Feliz Halloween e Feliz Dia do Programador, canta o Carnaval e dá os parabéns no seu dia.

Por voz, com o [Ei Pingo](#ei-pingo) ligado: "meus sites estão no ar?" e "meu aniversário é dia 5 de maio".

### Conversa

"Ei Pingo, que horas são?" e "ei Pingo, que dia é hoje?" ele responde sozinho, sem internet. Para perguntar qualquer
outra coisa, abra **Conversar com a IA…** no menu do botão direito, em **Ajustes**, cole uma chave da DeepSeek e ligue.
Depois é só dizer "ei Pingo, por que o céu é azul?". A resposta aparece no balão. Vem desligado. A mesma chave serve
para ele [explicar um erro](#explica-esse-erro) que você copiou.

- **Só o texto do que você disse vai para a DeepSeek** (modelo `deepseek-flash`), e o erro copiado, quando você pede que
  ele explique. Som, listas, agenda e arquivos não vão.
- **A resposta é só texto:** não abre, não apaga e não roda nada.
- **A chave fica neste computador**, trancada pelo Windows, e pode ser apagada na mesma tela.
- A DeepSeek guarda os dados na China e pode usá-los para treinar. Não fale senhas nem dados de clientes, e deixe desligado
  no computador da empresa.
- Cada pergunta gasta um pouco do crédito da sua conta na DeepSeek.

### Modo programador

Com um editor de código à vista (VS Code, Visual Studio, Cursor, os da JetBrains e outros), o Pingo senta com o notebook
e programa junto. De vez em quando ele acha um bug e fica uma fera, tem uma ideia, passa um café na cafeteira, cochila
em cima do teclado, explica o problema para um pato de borracha, procura o erro com uma lupa, manda o deploy de foguete,
apaga o notebook pegando fogo, come pizza ou comemora porque compilou. Desligue em **Programar comigo**, nos ajustes do
menu. Para isso ele só olha o nome do programa aberto, nunca o seu código.

### Para quem programa

O Pingo também trabalha. Tudo aqui **já vem ligado** e se desliga na aba **Dev** das listas (Ctrl+Alt+P), item por item.
Só três coisas esperam algo seu: o GitHub quer um token, a visita quer um convite e a explicação de erros quer a chave da
[Conversa](#conversa). Sem isso, elas ficam quietas e nada sai do computador.

| O que ele faz | Precisa de |
|---|---|
| [Avisa que terminou](#terminou) o build, o teste ou a instalação | nada |
| [Entra em pânico](#deploy-na-sexta-feira) com deploy na sexta-feira | nada |
| [Surta em tela cheia](#surtos-em-tela-cheia) com force push, conflito, erro repetido e mais | Git, em alguns |
| [Lembra do commit e do push](#commit-esquecido) | Git |
| [Dá o alerta](#alerta-de-segredo) quando uma chave ou senha vai entrar em um commit | Git |
| [Diz quem está em uma porta](#quem-está-na-3000) e oferece encerrar | nada |
| [Escreve o resumo para a daily](#resumo-para-a-daily) | Git |
| [Explica o erro](#explica-esse-erro) que você copiou | chave da DeepSeek |
| [Vigia o GitHub](#vigia-do-github): revisões pedidas e CI quebrado | token só de leitura |
| [Recebe e faz visitas](#visita) | servidor e convite |

Por voz, com o [Ei Pingo](#ei-pingo) ligado, ou pelos botões da aba **Dev**:

| Você fala | Ele faz |
|---|---|
| "Ei Pingo, quem está na 3000?" | mostra o programa que usa a porta e oferece encerrar |
| "Ei Pingo, explica esse erro" | explica em português o erro que você acabou de copiar |
| "Ei Pingo, resumo para a daily" | escreve o que você fez, pronto para colar |
| "Ei Pingo, falta commitar alguma coisa?" | diz o que está sem commit ou sem push em cada projeto |
| "Ei Pingo, posso fazer deploy?" | dá um conselho sincero, que depende do dia e da hora |
| "Ei Pingo, simula a sexta-feira" | faz a cena do pânico em qualquer dia, para você mostrar aos amigos |
| "Ei Pingo, surta!" | faz um dos [surtos](#surtos-em-tela-cheia), sorteado. "Simula um conflito", "simula um force push" e parecidos escolhem qual |

#### Deploy na sexta-feira

Você rodou o deploy. É sexta-feira. O Pingo viu.

Ele grita **"Deploy na sexta? Nããão! Socorro!"** e a tela inteira vira uma emergência: sirenes giram, faixas amarelas e
pretas avisam *NÃO FAÇA DEPLOY NA SEXTA*, um bando de pinguins corre de um lado para o outro e letras enormes dizem o
que todo mundo está pensando:

> **HOJE É SEXTA!**<br>
> VOCÊ RODOU "npm run deploy"<br>
> NUMA SEXTA-FEIRA!!!<br>
> ÀS 17:42 DA TARDE!<br>
> CADÊ O ROLLBACK?!<br>
> QUEM VAI ATENDER NO SÁBADO?<br>
> ADEUS, CHURRASCO…<br>
> "MAS NA MINHA MÁQUINA FUNCIONA"<br>
> AGORA É REZAR.

Vinte e cinco minutos depois ele volta, de lupa na mão, para perguntar se ainda está no ar. Ele está suando.

- **O que conta como deploy:** `npm run deploy`, `npm publish`, `vercel`, `netlify deploy`, `wrangler deploy`,
  `firebase deploy`, `docker push`, `kubectl apply`, `helm upgrade`, `terraform apply`, `gh release create` e parecidos,
  além do `git push` para `main`, `master`, `production` ou outro ramo que costuma ir para o ar.
- **Ele não impede nada.** É só um desenho por cima da tela, os cliques passam direto e o deploy segue. Dura uns 15
  segundos, ou até você apertar uma tecla.
- As luzes giram devagar e a tela não pisca, para não fazer mal a quem é sensível. Com um jogo, vídeo ou apresentação em
  tela cheia, o pânico cabe no balão.
- Vários comandos seguidos, no mesmo deploy, dão um susto só.

Na dúvida, pergunte antes: "ei Pingo, posso fazer deploy?". Na segunda ele deixa. Na sexta, a resposta é *"Nem pense.
Feche o terminal devagar."*

#### Surtos em tela cheia

A sexta-feira fez sucesso, e ele se empolgou. Cada um tem as suas cores, as suas frases e o seu bando de pinguins:

<p align="center">
  <img src="docs/imagens/surtos.webp" alt="Seis surtos em tela cheia: Conflito, Funcionou, Baixou a internet, Vai dormir, Tem senha aí e Sextou, com faixas coloridas e vários Pingos" width="720">
</p>

| Quando | O que ele grita |
|---|---|
| Você deu `git push --force` na `main`, ou em outro ramo que é de todos | **FORCE PUSH NA MAIN?!** "Ninguém dá git pull!!!" |
| O merge, o rebase ou o cherry-pick não se resolveu sozinho | **CONFLITO!** "Quem mexeu nisso?!" "Foi você, há três meses." |
| O mesmo comando quebrou três vezes seguidas | **DE NOVO?!** "É o cache. Sempre é o cache." |
| E, depois disso, deu certo | **FUNCIONOU!!!** "Ninguém encosta em nada!" |
| Uma senha ou chave vai entrar no commit | **TEM SENHA AÍ!** "Tira! Tira! Tira!" |
| Você roda um build ou teste entre 2h e 5h | **VAI DORMIR!** "Seu travesseiro abriu um chamado." |
| O `npm install` levou mais de 2 minutos | **BAIXOU A INTERNET!** "Precisava mesmo do is-odd?" |
| É sexta, passou das 16:30 | **SEXTOU!!!** "O que quebrou, quebrou." |

- **Depois da cena vem a parte útil:** o comando para desistir do merge, onde achar o commit que sumiu, como pedir a
  explicação do erro.
- **Ele não impede nada** e não mexe no seu projeto. Cada surto dura uns 10 segundos; uma tecla ou um clique encerra.
- Há um descanso de 10 minutos entre um e outro (menos para o force push, a senha e o FUNCIONOU!!!, que pode vir logo depois do DE NOVO?!). "Vai dormir" aparece uma vez por
  noite, e "Sextou", uma vez por sexta. Em um jogo, vídeo ou apresentação em tela cheia, ele se segura.
- Os comandos do Git ele percebe em alguns segundos, nos projetos que aparecem na aba **Dev**.
- Quer só ver? **Ensaiar um surto**, na aba **Dev**, tem um botão para cada. Para desligar todos: **Surtos em tela
  cheia**, na mesma aba.

#### Terminou!

Rode o build e vá fazer outra coisa. Quando um build, um teste, uma instalação de pacotes ou um deploy acaba, o Pingo
comemora ou avisa que quebrou, com o nome da tarefa.

- Só avisa do que demorou: **15 segundos ou mais** se deu certo, **6 segundos ou mais** se deu errado. Cancelou com
  Ctrl+C? Ele não diz nada.
- Conhece npm, pnpm, Yarn, Bun, Vite, Next.js, Cargo, .NET, Go, Gradle, Maven, Flutter, pip, pytest, Jest, Vitest,
  Playwright, Docker, CMake e outros. Dos scripts do `package.json`, ele se guia pelo nome: `build`, `test`, `deploy`.
- Servidores que ficam abertos, como `npm run dev`, não contam.
- Ele olha quais programas estão abertos e o comando que os abriu, só das ferramentas de programação. **O que aparece no
  terminal nunca é lido.**

#### Commit esquecido

Ele acha sozinho os projetos que você abriu há pouco no VS Code, no Cursor, no Windsurf e nos parentes deles; na aba
**Dev** dá para acrescentar ou tirar pastas. O lembrete aparece quando:

- há muita coisa mudada (10 arquivos ou 250 linhas) e o último commit foi há mais de 3 horas; ou
- há commits que só existem neste computador há mais de 5 horas.

Ele só lê: nunca faz commit, push ou qualquer outra mudança no seu projeto.

#### Alerta de segredo

*"Para tudo! Tem um segredo aí!"* Se um arquivo `.env`, uma chave de API, uma chave privada ou um endereço de banco com
senha estiver pronto para o próximo commit, ele avisa antes de você confirmar e diz como tirar. Se o commit já foi feito
e ainda não saiu do computador, ele avisa para não dar push.

- Reconhece as chaves da OpenAI, Anthropic, AWS, Google, GitHub, GitLab, Slack, Stripe, npm, Mercado Pago e outras, e
  deixa passar os exemplos, como `.env.example`.
- **O valor do segredo nunca é mostrado, guardado nem enviado.** Você vê só o arquivo e o tipo.
- É um lembrete, não uma garantia: um segredo de um tipo que ele não conhece passa.

#### Quem está na 3000?

O programa que ocupa a porta aparece no balão, com o nome e o que ele está rodando. Para fechá-lo, clique em
**Encerrar** e confirme.

- **Por voz ele só mostra.** Encerrar depende sempre do seu clique, porque o que não foi salvo nesse programa se perde.
- Programas do Windows são protegidos: ele diz quem é, mas não oferece encerrar.
- Antes de encerrar, ele confere se a porta ainda é do mesmo programa.

#### Resumo para a daily

Ele junta os seus commits do último dia de trabalho e os de hoje, projeto por projeto, e deixa o texto pronto para colar:

```text
Ontem (17/12):
- [loja] Corrige o cálculo do frete
- [loja] Testa o carrinho vazio

Hoje:
- [site] Troca a imagem da capa
- 

Impedimentos:
- Nenhum
```

Na segunda ele conta desde o último dia em que você trabalhou, mesmo que tenha sido sexta ou no fim de semana. Os
commits de outras pessoas e os "wip" ficam de fora. É tudo feito no computador, sem internet e sem a IA.

#### Explica esse erro

Copie o erro e diga "ei Pingo, explica esse erro". Ele responde o que aconteceu e por onde começar a consertar. Usa a
mesma chave da [Conversa](#conversa).

- **Ele só lê o que você copiou quando você pede.**
- Antes de o texto sair do computador, senhas, tokens e chaves que ele reconhece são trocados por `***`. Dê uma olhada
  mesmo assim se o erro for de um cliente.
- A resposta é só texto: ele não roda o conserto.

#### Vigia do GitHub

Cole um token na aba **Dev** e, a cada 3 minutos, ele olha duas coisas:

- **alguém pediu a sua revisão** em um pull request;
- **o CI quebrou** em um pull request seu ou em um commit seu no ramo principal.

Cada novidade é avisada uma vez, e a lista completa fica na aba **Dev**.

- **Ele só lê.** Crie o token em
  [github.com/settings/personal-access-tokens](https://github.com/settings/personal-access-tokens/new), com os
  repositórios que você quer vigiar e apenas permissões de leitura: *Pull requests*, *Commit statuses* e *Contents*.
- O token fica **só neste computador, criptografado pelo Windows** (DPAPI), e pode ser apagado na mesma aba.
- Esse tipo de token não enxerga todo CI. Quando faltar algum, a aba **Dev** avisa.

#### Visita

O Pingo de um amigo entra andando na sua tela, para, mostra um recado e vai embora acenando. Você manda o seu do mesmo
jeito, pela aba **Dev**.

1. Uma pessoa do grupo publica o [servidor da visita](server/README.md): na [hospedagem que ela já tem](server/php/README.md),
   com PHP, ou na conta grátis da Cloudflare.
2. Ela cria um convite para cada amigo. Cada convite vale por 7 dias e para uma pessoa só.
3. O amigo cola o convite na aba **Dev** dele. Pronto, os dois já podem se visitar.

- **Só entra quem foi convidado e aceitou.** Dá para tirar alguém da lista quando quiser.
- O recado é um texto de até 140 letras. Ele aparece na tela e **nunca vale como ordem** para o Pingo.
- O servidor guarda o recado só até o seu Pingo buscar. Enquanto isso, quem publicou o servidor consegue lê-lo: não
  mande senhas.

### Brincadeiras

Ligue **Brincar comigo** no menu do botão direito, em **Ajustes**, e ele apronta sozinho quando você para de mexer por alguns
segundos. Para brincar na hora, mesmo com isso desligado, use **Comandos > Brincar agora…** ou peça por voz:

| Você fala | O que acontece |
|---|---|
| "Ei Pingo, vamos brincar" | ele escolhe |
| "Ei Pingo, faz bolhas" | molha a varinha, sopra e solta 18 bolhas; estoure passando o mouse |
| "Ei Pingo, joga bola" | rebata com o mouse e não deixe cair três vezes |
| "Ei Pingo, joga um aviãozinho" | pegue o avião de papel, que desvia de você |
| "Ei Pingo, pega-pega" | ele foge do mouse; pegue três vezes |
| "Ei Pingo, pesca o ponteiro" | joga a linha, fisga o ponteiro do mouse e o puxa para o lado dele |
| "Ei Pingo, chuta o ponteiro" | dá um chute no ponteiro, que sai quicando pela tela |
| "Ei Pingo, surfa numa janela" | sobe numa janela aberta e surfa nela de um lado para o outro |
| "Ei Pingo, pula numa janela" | usa uma janela de cama elástica, que afunda e devolve o pulo |
| "Ei Pingo, dá uma cabeçada" | corre e bate de cabeça na lateral de uma janela, que balança |
| "Ei Pingo, toca guitarra", "tira uma selfie" ou "faz malabarismo" | ele se apresenta |

As últimas cinco mexem no ponteiro ou nas janelas; sem nenhuma janela por perto, ou se o ponteiro estiver escondido, ele
conta uma piada no lugar. Para arrastar a janela, ele só pede ao Windows que a mova: nada é clicado, digitado nem lido
dentro dela. Mexa o mouse com firmeza, ou comece a digitar, que ele larga tudo, devolve a janela ao lugar e para.

### Quando você sai

Com 12 minutos sem ninguém usar o computador, o Pingo se diverte com a tela, uma cena diferente a cada vez:

<p align="center">
  <img src="docs/imagens/ocioso.webp" alt="Seis cenas da bagunça do Pingo com a tela parada: ele varre a tela com um rodo, o monitor com pixels queimados e trincado, desenhos a giz num quadro-negro, um aquário com peixes, neve caindo com um boneco de neve e bandeirinhas e luzes de festa" width="720">
</p>

- **varre a tela** com um rodo até apagar tudo;
- finge que **queimou os pixels e trincou o monitor**;
- **tropeça no fio** e deixa a tela preta;
- **desenha com giz** por cima do que está aberto;
- enche a tela de **água e peixes**, como um aquário;
- faz **nevar**, com a neve se juntando embaixo;
- pendura **enfeites e bandeirinhas** de festa.

Detalhes:

- **É só um desenho por cima.** Suas janelas continuam lá, nada é apagado de verdade, e ele some na hora em que você mexe
  no mouse ou no teclado.
- **Nada se repete à toa:** ele sorteia as cenas e só repete uma depois de todas terem passado; ao reiniciar o computador,
  o sorteio recomeça. Nada pisca, para não cansar a vista: o que brilha muda devagar.
- Não aparece com vídeo, jogo ou apresentação em tela cheia, em chamadas, no descanso do Pomodoro ou com a tela bloqueada.
  Se ninguém voltar por duas horas, ele sossega até você voltar.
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

Quem programa tem mais alguns, como "quem está na 3000?": [veja a tabela](#para-quem-programa).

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
- "Ei Pingo, simula a sexta-feira" também é zoeira, e da boa: [veja a cena](#deploy-na-sexta-feira). E "Ei Pingo,
  surta!" sorteia [um destes](#surtos-em-tela-cheia).
- A piada, a dança e as [brincadeiras](#brincadeiras) funcionam mesmo com os comandos desligados.

**Só existem os comandos destas duas tabelas, os de [quem programa](#para-quem-programa) e os da tabela de
brincadeiras.** Ele não roda nenhum outro, venha de onde vier o texto.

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

<!-- medir 0.7.0: os números abaixo são da 0.6.2 -->

| Medida | Parado | Andando |
|---|---|---|
| Memória privada | 16 MB | 16 MB |
| CPU (do total do computador) | 0,040% | 0,061% |

Medido na versão 0.6.2, em um Ryzen 7 5700X, no tamanho mini, por 45 segundos. No tamanho médio são 40 MB de memória. Ao
abrir ou trocar de tamanho, a memória passa de 100 MB por instantes. Digitando com você no modo programador, foram 37 MB
e 0,32% de CPU. O show do hacker, com os doze terminais, chega a cerca de 200 MB por 20 segundos. Escondido por causa de
uma tela cheia, ele não gastou CPU mensurável.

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
| Funções para quem programa: o que está ligado e as pastas dos projetos | `%APPDATA%\br.pingo.desktop\dev.json` | ✅ Pronto |
| GitHub: o que já foi avisado, e o token criptografado | `github.json` e `github.chave`, em `%APPDATA%\br.pingo.desktop` | ✅ Pronto |
| Visita: servidor, seu nome e amigos, e o segredo da conta criptografado | `visita.json` e `visita.chave`, em `%APPDATA%\br.pingo.desktop` | ✅ Pronto |
| O que ele baixou para entender a fala (190 MB) | `%LOCALAPPDATA%\br.pingo.desktop\ouvido` | ✅ Pronto |
| Tamanho e lugar da janela das listas | `%APPDATA%\br.pingo.desktop\painel.json` | ✅ Pronto |

> [!WARNING]
> O arquivo das listas não é criptografado. Não guarde senhas nas notas.

Os arquivos `.chave` são criptografados pelo próprio Windows (DPAPI) e só abrem com o seu usuário, neste computador.
Copiados para outro lugar, não servem para nada.

O servidor da [visita](#visita) só leva recados, não os dados desta tabela. Mais adiante, um **servidor próprio** vai
compartilhar esses dados entre o PC pessoal e o da empresa (fase 6). Mesmo com ele, cada computador guarda a sua cópia:
sem internet o Pingo continua funcionando e, quando a conexão volta, os dois se atualizam. Até lá, cada computador tem
os seus próprios dados.

## Segurança

**Hoje:** o Pingo não pede conta e só grava os arquivos da tabela acima. O link de um desejo só abre no navegador quando
você clica nele. Ele só usa a internet para seis coisas, e as duas primeiras não levam dados seus:

- perguntar ao GitHub, uma vez por dia, se há versão nova (só o Pingo instalado) e baixá-la se você aceitar
- baixar o que precisa para entender a fala, se você ligar o "ei Pingo"
- mandar suas perguntas para a DeepSeek, se você ligar a [Conversa](#conversa), e o erro copiado, sem os segredos que ele
  reconhece, quando você pede para explicar
- abrir a primeira página dos sites que você mandou vigiar e, se nenhum responder, uma página da Microsoft, para saber
  se a internet caiu
- ler no GitHub as revisões e o CI, se você puser um [token](#vigia-do-github)
- mandar e buscar recados no [servidor da visita](#visita), se você entrar em um

Os nomes dos seus projetos, os commits e os programas abertos são olhados só no computador e não vão para lugar nenhum.

Os [comandos](#comandos) vêm desligados, são uma lista fechada, e os que apagam ou mudam algo esperam o seu clique. O
"hackeie" só mostra textos inventados. Encerrar o programa que ocupa uma porta segue a mesma regra: só pelo botão, com
confirmação. O recado de uma visita, o texto de um erro e o que vem do GitHub são só mostrados na tela, nunca obedecidos.

Tudo o que ele baixa é conferido (SHA-256) antes de ser usado. O microfone nunca é aberto sem você ligar o "ei Pingo".

**Regras já definidas para as próximas fases:**

- A chave da Claude fica só no servidor; o computador nunca a recebe.
- A IA apenas pede uma ação. Quem decide é o programa no computador, com a sua confirmação, para que um texto
  malicioso em um site ou arquivo não consiga autorizar nada.
- Comandos e acesso remoto vêm desligados por padrão no PC da empresa.
- No acesso remoto, só entram aparelhos com login e autorizados antes. Quem está no computador vê um aviso durante
  toda a sessão e pode encerrá-la a qualquer momento.

## Instalar

1. **[Baixe o instalador](https://github.com/Leozinnh/pingo/releases/latest/download/Pingo_x64-setup.exe)**
   (`Pingo_x64-setup.exe`, 89 MB).
2. Abra o arquivo. Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e depois em **Executar
   assim mesmo**. O aviso aparece porque o instalador não tem assinatura digital.
3. Siga até o fim, na companhia do próprio Pingo, que aparece no instalador. Depois ele pula para a sua tela; clique
   nele com o botão direito para ver o menu.

<p align="center">
  <img src="docs/imagens/instalador.webp" alt="Telas do instalador, em roxo: o Pingo acena, digita, faz festa e, na desinstalação, fica triste na chuva" width="720">
</p>

As outras versões ficam em [Releases](https://github.com/Leozinnh/pingo/releases). O instalador:

- instala só para o seu usuário, sem pedir senha de administrador
- deixa o Pingo abrindo junto com o Windows (dá para desligar nos ajustes do menu)
- baixa o [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) se o computador ainda não tiver

### Instalar com um Digispark

O [Digispark](tools/digispark/README.md) é uma plaquinha USB que se passa por teclado. Conectada, ela digita o comando
que baixa e instala a **última versão**, já com o tamanho mini, o "ei Pingo", as brincadeiras, a bagunça e as [funções
para quem programa](#para-quem-programa) ligados. Nada acontece antes de alguém ler a tela e apertar **Enter**.

**Gravar a placa** (uma vez só; ela continua servindo para as próximas versões):

1. Instale o [Arduino IDE](https://www.arduino.cc/en/software). Em **Arquivo > Preferências**, cole em **URLs adicionais
   para gerenciadores de placas**:

   ```text
   https://raw.githubusercontent.com/digistump/arduino-boards-index/master/package_digistump_index.json
   ```

2. Em **Ferramentas > Placa > Gerenciador de placas**, procure **Digistump AVR Boards** e instale.
3. Baixe os [drivers](https://github.com/digistump/DigistumpArduino/releases/download/1.6.7/Digistump.Drivers.zip),
   extraia e abra o `Install Drivers`.
4. Abra o [`instalar-pingo.ino`](tools/digispark/instalar-pingo/instalar-pingo.ino) e escolha a placa **Digispark
   (Default - 16.5mhz)**.
5. Com a placa **fora** do computador, clique em **Enviar**. Conecte só quando aparecer `Plug in device now`.
6. Quando terminar, tire a placa: em alguns segundos ela começa a digitar neste computador também.

**Usar:**

1. Deixe o Caps Lock desligado, conecte a placa e não mexa no teclado por uns 10 segundos.
2. Leia a tela e aperte **Enter**.
3. Quando o LED piscar, pode tirar a placa.

O programa vem pronto para o teclado brasileiro (ABNT2). Use só em computadores seus ou com a permissão do dono. O
teclado americano e o que fazer se der errado estão no [guia do Digispark](tools/digispark/README.md).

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
   mesmo número (por exemplo, `v0.7.0`), arraste o `instalador\Pingo_x64-setup.exe` sem mudar o nome e publique.

O botão de baixar deste README passa a entregar a versão nova na hora. Em até um dia, cada Pingo instalado percebe a versão nova e oferece a atualização.

## Testar e medir

| Para | Comando |
|---|---|
| Testar o comportamento | `npm --prefix apps/desktop run test` |
| Testar o servidor da visita (Node.js 22.18 ou mais novo; a parte em PHP só roda se o computador tiver um) | `npm --prefix server run teste` |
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
│  ├─ src-tauri/src/    código em Rust: janela, comportamento, menu, voz, Pomodoro, agenda, banco e funções para programadores
│  ├─ painel/           janela das listas, em TypeScript
│  └─ scripts/          medição de desempenho e preparo do reconhecedor de fala
├─ server/              servidor da visita, para a sua hospedagem com PHP ou a sua conta da Cloudflare
├─ tools/estudio/       estúdio 3D em TypeScript, que gera as animações
├─ tools/digispark/     placa USB que instala o Pingo
├─ assets/sprites/      animações prontas, usadas pelo programa
├─ assets/roupas/       gorro, chapéus e outras peças, por cima das animações
└─ docs/                documentação e imagens
```

## Documentação

- [Servidor da visita: escolher onde publicar, convidar e apagar](server/README.md)
- [Servidor da visita na sua hospedagem, com PHP](server/php/README.md)
- [Instalar com um Digispark](tools/digispark/README.md)
- [Arquitetura, decisões e fases](docs/arquitetura.md)
- [Como o mascote funciona por dentro](docs/arquitetura.md#mascote-fase-2)
- [Formato das animações](docs/arquitetura.md#formato-dos-sprites)
