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
> O projeto está na **fase 2 de 8**. Hoje o Pingo é um mascote: anda, reage ao mouse e guarda seus ajustes.
> Agenda, tarefas, listas, notas, voz e chat **ainda não existem**. Veja [o que vem depois](#o-que-vem-depois).

## Conheça o Pingo

<table>
  <tr>
    <td align="center"><img src="docs/imagens/andar.webp" width="200" alt="Pingo andando"><br><b>Andar</b><br>passeia pela tela</td>
    <td align="center"><img src="docs/imagens/parado.webp" width="200" alt="Pingo parado, piscando"><br><b>Parado</b><br>respira, pisca e olha em volta</td>
    <td align="center"><img src="docs/imagens/sentado.webp" width="200" alt="Pingo sentado balançando os pés"><br><b>Sentado</b><br>descansa na barra de tarefas</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/imagens/susto.webp" width="200" alt="Pingo pulando de susto"><br><b>Susto</b><br>quando o mouse chega nele</td>
    <td align="center"><img src="docs/imagens/festa.webp" width="200" alt="Pingo girando entre confetes"><br><b>Festa</b><br>quando você clica nele</td>
    <td align="center"><img src="docs/imagens/digitar.webp" width="200" alt="Pingo digitando no notebook"><br><b>Digitar</b><br>animação pronta, ainda sem uso no app</td>
  </tr>
</table>

## O que ele já faz

- **Passeia pela tela** no ritmo do monitor, girando o corpo para mudar de direção.
- **Senta na barra de tarefas** quando há espaço para as pernas.
- **Reage ao mouse:** leva susto quando o cursor passa por cima e comemora quando você clica.
- **Pode ser arrastado.** Solto do alto, ele cai e fica tonto, com passarinhos em volta da cabeça *(em acabamento)*.
- **Tem um menu**, com o botão direito nele ou pelo ícone ao lado do relógio:
  - passear pela tela, ficar parado ou ficar no cantinho
  - tamanho pequeno, médio, grande ou muito grande
  - esconder, mostrar ou fechar
- **Lembra dos seus ajustes** na próxima vez que abrir.

### Quanto ele pesa

| Medida | Parado | Andando |
|---|---|---|
| Memória privada | 22 MB | não medida em separado |
| CPU (do total do computador) | 0,022% | 0,057% |

Medido em um Ryzen 7 5700X. Ao abrir, a memória chega a cerca de 138 MB por instantes. Os números de CPU são de uma
medição da versão anterior.

## O que vem depois

| Fase | O que entra | Situação |
|:---:|---|---|
| 1 | **Personagem:** modelo 3D e animações | ✅ Pronto |
| 2 | **Mascote na tela:** andar, sentar, susto, festa, arrastar, menu | ✅ Funcionando; queda e tontura em acabamento |
| 3 | **Agenda, tarefas, compras, desejos e notas**, salvos no próprio computador | Planejado |
| 4 | **Convivência:** sentar na janela ativa, sumir em tela cheia, vários monitores, instalador | Planejado |
| 5 | **Chat** com a Claude, por meio de um servidor próprio | Planejado |
| 6 | **Sincronização** entre dois computadores e lembretes | Planejado |
| 7 | **Ações:** abrir programas e arquivos, sempre com confirmação | Planejado |
| 8 | **Arquivos** entre computadores | Planejado |

Voz e avisos no celular também estão em estudo. Nada marcado como planejado existe no programa de hoje.

## Onde ficam os dados

**Tudo é salvo no armazenamento do próprio computador.** Agenda, tarefas, lista de compras, lista de desejos e
notas vão funcionar sem internet, sem conta e sem servidor.

| Dado | Onde fica | Situação |
|---|---|---|
| Ajustes (tamanho, onde ele fica) | `%APPDATA%\br.pingo.desktop\ajustes.json` | ✅ Pronto |
| Agenda, tarefas, compras, desejos e notas | `%APPDATA%\br.pingo.desktop\pingo.db` (banco SQLite) | Planejado, fase 3 |

Mais adiante, um **servidor próprio** vai compartilhar esses dados entre o PC pessoal e o da empresa (fase 6).
Mesmo com ele, cada computador guarda a sua cópia: sem internet o Pingo continua funcionando e, quando a conexão
volta, os dois se atualizam. Até lá, cada computador tem os seus próprios dados.

## Segurança

**Hoje:** o código do Pingo não acessa a internet, não pede conta e só grava o arquivo de ajustes.

**Regras já definidas para as próximas fases:**

- A chave da Claude fica só no servidor; o computador nunca a recebe.
- A IA apenas pede uma ação. Quem decide é o programa no computador, com a sua confirmação, para que um texto
  malicioso em um site ou arquivo não consiga autorizar nada.
- Comandos e acesso remoto vêm desligados por padrão no PC da empresa.

## Como rodar

Ainda não há instalador: é preciso gerar o programa a partir do código.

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
│  ├─ src-tauri/src/    código em Rust: janela, comportamento, menu e ajustes
│  ├─ painel/           lugar do painel da fase 3 (por enquanto, só um aviso)
│  └─ scripts/          medição de CPU, memória e fluidez
├─ tools/estudio/       estúdio 3D em TypeScript, que gera as animações
├─ assets/sprites/      animações prontas, usadas pelo programa
└─ docs/                documentação e imagens
```

## Documentação

- [Arquitetura, decisões e fases](docs/arquitetura.md)
- [Como o mascote funciona por dentro](docs/arquitetura.md#mascote-fase-2)
- [Formato das animações](docs/arquitetura.md#formato-dos-sprites)
