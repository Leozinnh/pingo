<p align="center">
  <img src="docs/imagens/capa.webp" alt="Quatro poses do Pingo sobre a barra de tarefas: andando, sentado, digitando no notebook e comemorando com confetes" width="100%">
</p>

<p align="center">
  <b>Mascote de desktop para Windows, a caminho de virar assistente pessoal.</b><br>
  Um pinguim 3D de moletom roxo, óculos pretos e headset RGB que passeia pela sua tela.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-4b3a8c?style=flat-square" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Tauri-2-4b3a8c?style=flat-square" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-est%C3%A1vel-4b3a8c?style=flat-square" alt="Rust estável">
  <img src="https://img.shields.io/badge/TypeScript-est%C3%BAdio%203D-4b3a8c?style=flat-square" alt="TypeScript no estúdio 3D">
</p>

> [!NOTE]
> O projeto está na **fase 3 de 9**. Hoje o Pingo é um mascote que também cuida das suas tarefas, compras, desejos e notas.
> Pomodoro, agenda, voz, chat e acesso remoto **ainda não existem**. Veja [o que vem depois](#o-que-vem-depois).

## Conheça o Pingo

<table>
  <tr>
    <td align="center"><img src="docs/imagens/andar.webp" width="200" alt="Pingo andando"><br><b>Andar</b><br>passeia pela tela</td>
    <td align="center"><img src="docs/imagens/parado.webp" width="200" alt="Pingo parado, piscando"><br><b>Parado</b><br>respira, pisca e olha em volta</td>
    <td align="center"><img src="docs/imagens/sentado.webp" width="200" alt="Pingo sentado balançando os pés"><br><b>Sentado</b><br>descansa na barra de tarefas</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/imagens/susto.webp" width="200" alt="Pingo pulando de susto"><br><b>Susto</b><br>quando o mouse chega nele</td>
    <td align="center"><img src="docs/imagens/festa.webp" width="200" alt="Pingo girando entre confetes"><br><b>Festa</b><br>quando você clica nele ou conclui uma tarefa</td>
    <td align="center"><img src="docs/imagens/digitar.webp" width="200" alt="Pingo digitando no notebook"><br><b>Digitar</b><br>animação pronta, ainda sem uso no app</td>
  </tr>
</table>

## O que ele já faz

- **Passeia pela tela** no ritmo do monitor, girando o corpo para mudar de direção.
- **Se ajusta ao computador:** reconhece se ele é forte, médio ou fraco e escolhe os quadros por segundo sozinho.
- **Senta na barra de tarefas** quando há espaço para as pernas.
- **Senta na janela que você está usando:** de vez em quando pula para a borda de cima dela, longe dos botões, e vai
  junto se você a mover. Se ela for minimizada, fechada ou coberta, ele cai de volta no chão.
- **Reage ao mouse:** leva susto quando o cursor passa por cima e comemora quando você clica.
- **Guarda suas listas:** um clique nele abre tarefas, compras, desejos e notas. [Veja como usar](#listas-do-dia-a-dia).
- **Pode ser arrastado.** Solto, ele cai sentado e se levanta. Se for de muito alto, fica tonto, com passarinhos em
  volta da cabeça.
- **Passeia entre os monitores:** passa andando de um para o outro e, se um for mais alto ou mais baixo, pula.
- **Some em tela cheia:** com vídeo, jogo ou apresentação no monitor em que está, ele sai da frente e depois volta.
- **Brinca, se você quiser:** conta piadas, pendura-se no ponteiro do mouse e tenta empurrar uma janela. Vem desligado,
  só começa com o computador parado, e basta mexer o mouse com firmeza para ele soltar. Não clica, não digita e não lê
  o que está escrito nas janelas.
- **Tem um menu com a cara dele**, com o botão direito nele ou pelo ícone ao lado do relógio:
  - passear pela tela, ficar parado ou ficar no cantinho
  - ligar e desligar as brincadeiras e o Pomodoro
  - cinco tamanhos, do mini ao muito grande
  - abrir junto com o Windows (vem desligado)
  - esconder, mostrar ou fechar
- **Lembra dos seus ajustes** na próxima vez que abrir.

### Listas do dia a dia

Clique no Pingo, ou aperte **Ctrl+Alt+P** em qualquer programa, e comece a digitar. Ele entende o que você escreve:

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

Medido em um Ryzen 7 5700X, no tamanho mini, por 45 segundos. Tamanhos maiores usam mais memória. Ao abrir ou trocar
de tamanho, a memória passa de 100 MB por instantes. Escondido por causa de uma tela cheia, ele não gastou CPU
mensurável.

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
| 3 | **Tarefas, compras, desejos, notas, Pomodoro e agenda**, salvos no próprio computador | Em desenvolvimento |
| 4 | **Convivência:** sentar na janela ativa, instalador | Planejado |
| 5 | **Chat** com a Claude, por meio de um servidor próprio | Planejado |
| 6 | **Sincronização** entre dois computadores e lembretes | Planejado |
| 7 | **Ações:** abrir programas e arquivos, sempre com confirmação | Planejado |
| 8 | **Arquivos** entre computadores | Planejado |
| 9 | **Acesso remoto próprio:** ver e controlar o outro computador, como no AnyDesk, sem sessão que cai a cada poucos minutos | Planejado |

Voz e avisos no celular também estão em estudo. Nada marcado como planejado existe no programa de hoje.

## Onde ficam os dados

**Tudo é salvo no armazenamento do próprio computador.** Tarefas, compras, desejos e notas funcionam sem internet,
sem conta e sem servidor. O que você apaga some da tela, mas ainda fica guardado no arquivo.

| Dado | Onde fica | Situação |
|---|---|---|
| Ajustes (tamanho, onde ele fica) | `%APPDATA%\br.pingo.desktop\ajustes.json` | ✅ Pronto |
| Tarefas, compras, desejos e notas | `%APPDATA%\br.pingo.desktop\pingo.db` (banco SQLite) | ✅ Pronto |
| Pomodoro: tempos e contagem do dia | `%APPDATA%\br.pingo.desktop\pomodoro.json` | ✅ Pronto |
| Tamanho e lugar da janela das listas | `%APPDATA%\br.pingo.desktop\painel.json` | ✅ Pronto |
| Agenda | no mesmo `pingo.db` | Planejado, fase 3 |

> [!WARNING]
> O arquivo das listas não é criptografado. Não guarde senhas nas notas.

Mais adiante, um **servidor próprio** vai compartilhar esses dados entre o PC pessoal e o da empresa (fase 6).
Mesmo com ele, cada computador guarda a sua cópia: sem internet o Pingo continua funcionando e, quando a conexão
volta, os dois se atualizam. Até lá, cada computador tem os seus próprios dados.

## Segurança

**Hoje:** o código do Pingo não acessa a internet, não pede conta e só grava os arquivos da tabela acima.
O link de um desejo só abre no navegador quando você clica nele.

**Regras já definidas para as próximas fases:**

- A chave da Claude fica só no servidor; o computador nunca a recebe.
- A IA apenas pede uma ação. Quem decide é o programa no computador, com a sua confirmação, para que um texto
  malicioso em um site ou arquivo não consiga autorizar nada.
- Comandos e acesso remoto vêm desligados por padrão no PC da empresa.
- No acesso remoto, só entram aparelhos com login e autorizados antes. Quem está no computador vê um aviso durante
  toda a sessão e pode encerrá-la a qualquer momento.

## Como rodar

Ainda não há um instalador publicado para baixar: é preciso gerar o programa a partir do código.

**Você vai precisar de:**

- Windows 10 ou 11 com [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (já vem no Windows 11)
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

### Gerar o instalador

```powershell
npm --prefix apps/desktop run instalador
```

Na primeira vez, o Tauri baixa sozinho as ferramentas de instalador (cerca de 2,5 MB). O arquivo sai em
`apps\desktop\src-tauri\target\release\bundle\nsis` e serve para levar o Pingo a outro computador:

- instala só para o seu usuário, sem pedir senha de administrador
- baixa o WebView2 se o computador ainda não tiver
- ao desinstalar, mantém suas listas, a não ser que você marque a opção de apagar os dados

O instalador não tem assinatura digital, então o Windows pode mostrar um aviso de "editor desconhecido".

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
| Luz, câmera, tamanho | `cena.ts` |

Para levar a mudança ao programa, refaça as imagens (usa o Edge ou o Chrome já instalado) e gere o Pingo de novo:

```powershell
npm --prefix tools/estudio run sprites
npm --prefix apps/desktop run build
```

## Estrutura de pastas

```text
pingo/
├─ apps/desktop/        o programa para Windows
│  ├─ src-tauri/src/    código em Rust: janela, comportamento, menu, Pomodoro e banco de dados
│  ├─ painel/           janela das listas, em TypeScript
│  └─ scripts/          medição de CPU, memória e fluidez
├─ tools/estudio/       estúdio 3D em TypeScript, que gera as animações
├─ assets/sprites/      animações prontas, usadas pelo programa
└─ docs/                documentação e imagens
```

## Documentação

- [Arquitetura, decisões e fases](docs/arquitetura.md)
- [Como o mascote funciona por dentro](docs/arquitetura.md#mascote-fase-2)
- [Formato das animações](docs/arquitetura.md#formato-dos-sprites)
