# Plano do acesso remoto

Ver a tela de um computador e usar o mouse e o teclado dele a partir do outro, como no AnyDesk, mas com o próprio Pingo.
**Nada disto existe no Pingo ainda.** Só a [etapa 0](#resultado-da-etapa-0), um teste descartável, foi feita.

## Como vai ser usar

1. No PC de casa: menu do Pingo → **Acesso remoto** → **Permitir que me acessem** (vem desligado).
2. Uma vez só, os dois PCs são ligados: cada um mostra o mesmo número de 6 dígitos e você confirma nos dois.
3. No outro PC: menu → **Acessar** → **PC de casa**. A tela abre em uma janela.
4. No PC acessado, o Pingo mostra uma faixa com quem está usando e o botão **Encerrar**, durante toda a sessão.

## As peças

| Peça | O que faz | Com o quê |
|---|---|---|
| Janela da sessão | Captura, comprime, envia e mostra a imagem | WebRTC do WebView2, o mesmo motor que já abre o painel. Só existe durante a sessão |
| Mãos | Recebe os comandos e mexe o mouse e o teclado | Rust, com `SendInput` do Windows |
| Porteiro | Login, lista de aparelhos e apresentação de um PC ao outro | Servidor pequeno, em TypeScript |
| Repasse | Leva a imagem quando a rede não deixa os PCs se falarem direto | Serviço TURN, pela porta 443 se as outras estiverem fechadas |

A imagem vai **direto de um PC ao outro**, criptografada. Passar pelo repasse é o plano B, e ele também não consegue vê-la.

### Por que começar pelo WebView2

O plano antigo era escrever em Rust a captura, o vídeo e a conexão. O WebView2 já traz as três coisas, inclusive o ajuste da
qualidade quando a internet piora. Isso corta a maior parte do trabalho e o código fica em TypeScript. O custo é memória
durante a sessão. A etapa 0 deu certo no PC de casa. Se pesar demais no PC da empresa, só o lado que **envia** passa para Rust (captura do
Windows com `str0m`); quem assiste não muda.

### Servidor

Recomendação: **Cloudflare** (Workers com Durable Objects e TURN), sem máquina para cuidar. Valores vistos em 24/12/2026:

- Porteiro: o plano gratuito inclui 100 mil pedidos por dia, e conexões paradas não gastam tempo de uso.
- Repasse: os primeiros 1.000 GB por mês são gratuitos; depois, US$ 0,05 por GB. Uma sessão a 4 Mb/s gasta perto de 1,8 GB
  por hora (conta minha, a medir), então a cota daria mais de 500 horas por mês.

A alternativa é um servidor alugado com Node e coturn: tudo seu, mas com mensalidade, atualizações e segurança por sua conta.
Este porteiro já é a primeira parte do servidor da fase 5; o login serve para os dois.

## Segurança

- **Desligado por padrão** em todo computador. No PC da empresa, ligar só com a autorização de quem cuida dos computadores
  de lá, tanto para ser acessado quanto para acessar outro a partir da rede da empresa.
- **Cada aparelho tem a sua chave**, criada nele e guardada com a criptografia do Windows. O servidor só conhece a parte pública.
- **O servidor não consegue se passar por um PC:** cada lado assina os dados da conexão com a sua chave, e o outro confere
  com a que foi aprovada no número de 6 dígitos.
- **Entrar exige login e aparelho aprovado**, além de um PIN digitado a cada sessão. Errar várias vezes bloqueia por um tempo.
- **Dois jeitos de aceitar:** alguém clica em **Aceitar** no PC acessado (padrão), ou entrada sem ninguém presente, ligada à
  parte e só para aparelhos escolhidos.
- **Aviso o tempo todo**, botão **Encerrar**, atalho de emergência e registro de quem entrou, quando e por quanto tempo.
- **Só gente controla.** A IA do Pingo não inicia sessão nem manda mouse ou teclado por esse caminho.
- **Copiar e colar** só texto, desligado até você ligar. Arquivos ficam para a fase 8, com confirmação.
- As credenciais do repasse são criadas pelo servidor e valem por pouco tempo. Nenhuma chave vai no programa nem no GitHub.

## Etapas

Cada uma termina com um teste seu antes da próxima.

| Etapa | O que entra | Está pronta quando |
|:---:|---|---|
| 0 ✅ | **Teste pequeno**, sem servidor nem conta: duas janelas neste PC, uma enviando a tela e outra mostrando | Medidos atraso, CPU e memória, e decidido WebView2 ou Rust |
| 1 | **Só olhar**, entre dois PCs: porteiro, login, ligação dos aparelhos, faixa de aviso e Encerrar | Você vê a tela do outro PC, e um aparelho não aprovado é recusado |
| 2 | **Controlar:** mouse, teclado com acentos, atalhos como Alt+Tab, soltar teclas presas se a conexão cair | Dá para programar no outro PC |
| 3 | **Aguentar o dia a dia:** voltar sozinho quando a internet oscila, repasse, não deixar o PC dormir, vários monitores, qualidade | 2 horas seguidas, com a internet desligada e religada no meio |
| 4 | **Conforto:** entrada sem ninguém presente, copiar e colar texto, som, "ei Pingo, acesse o PC de casa", animação do Pingo | Uso diário sem o AnyDesk |
| 5 | **Opcional:** serviço do Windows para a tela de bloqueio e as janelas de administrador | Decidir depois de usar as anteriores |

### Metas da etapa 0

- Atraso entre mexer e ver: até 100 ms na mesma rede.
- No PC que envia, a 1080p e 30 quadros: até 15% de CPU, com a placa de vídeo comprimindo.
- Sem sessão aberta: o mesmo peso de hoje, porque nada fica carregado.

### Resultado da etapa 0

Feita em 24/12/2026 no PC de casa (Ryzen 7 5700X, RTX 4060), com a tela em 1080p e tudo no mesmo PC, sem passar por rede.
CPU é a parte do PC inteiro; a memória soma todos os processos daquele lado.

| Situação | Quadros por segundo | Atraso típico | CPU de quem envia | Memória: envia / mostra |
|---|:---:|:---:|:---:|:---:|
| Captura e envio a 30, sem ajuste fino | 29 | 165 a 180 ms | 2,0% | 176 / 163 MB |
| **Captura e envio a 60, texto rolando** | 54 | **85 ms** | 4,2% | 177 / 154 MB |
| O mesmo, com a tela toda se mexendo | 55 | 79 ms | 3,6% | 178 / 156 MB |
| O mesmo, limitado a 5 Mb/s | 32 | 140 a 165 ms | 2,5% | 173 / 149 MB |
| Sem a placa de vídeo comprimindo, 8 Mb/s | 54 | 90 a 105 ms | 5,3% | 143 / 154 MB |

**Decisão: WebView2 nos dois lados**, a confirmar no PC da empresa. O que aprendemos:

- **Capturar sempre a 60**, mesmo com internet lenta: a captura espera cerca de três quadros, e a 30 isso já custa 115 ms.
- **Começar com a velocidade certa** (`x-google-start-bitrate`) em vez de esperar a conexão descobri-la.
- A janela de escolher a tela some com `--use-fake-ui-for-media-stream`. É um ajuste do Chromium sem garantia de continuar
  existindo. Por isso a sessão usa uma pasta de dados só dela e só abre páginas do próprio Pingo, e se o ajuste sumir a
  janela de escolha volta a aparecer.
- Sem a placa de vídeo, a compressão ocupa quase um núcleo inteiro deste processador. Em um PC fraco isso pode pesar.

**O que falta medir:** o PC da empresa, uma rede de verdade (que soma o atraso dela), o uso da placa de vídeo e o tempo do
próprio monitor, que não entra na conta. O teste foi feito em `.cache/remoto`, fora do repositório.

## Limites conhecidos

- **Janelas de administrador:** o Windows não deixa um programa comum mandar mouse e teclado para elas. Até a etapa 5, a
  sessão mostra um aviso quando isso acontece.
- **Tela de bloqueio e pedido de permissão do Windows (UAC):** não são controláveis antes da etapa 5. O PC precisa estar ligado,
  acordado e com a sessão aberta.
- **Rede da empresa** pode barrar tudo, mesmo o repasse. Não vamos tentar contornar bloqueios.

## O que muda na ordem das fases

A fase 9 era a última. Ela pode vir antes, porque só depende do login e do porteiro, não do chat nem da sincronização. As
etapas 1 a 4 entrariam logo depois da parte de login da fase 5.

## Enquanto não fica pronto

O [RustDesk](https://github.com/rustdesk/rustdesk) é aberto, faz o mesmo que o AnyDesk e aceita servidor próprio. Serve para uso
imediato e para comparar. O código dele é AGPL-3.0: não copiar para o Pingo, para não herdar essa licença.

## Fontes

- [Captura de tela no WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_27)
- [Desktop Duplication](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/desktop-dup-api) e
  [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput)
- [Preço do TURN](https://developers.cloudflare.com/realtime/sfu/pricing/),
  [portas e credenciais](https://developers.cloudflare.com/realtime/turn/generate-credentials/) e
  [Durable Objects](https://developers.cloudflare.com/durable-objects/platform/pricing/)
- [str0m](https://github.com/algesten/str0m)
