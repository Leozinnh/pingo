# Servidor da visita

Com ele, o Pingo de um amigo atravessa a sua tela, para, mostra um recado e vai embora acenando.

É um programa pequeno que você publica na **sua** hospedagem ou conta da Cloudflare. Ele só guarda os recados até o Pingo do
outro lado buscar. Não existe um servidor central do projeto: cada grupo de amigos usa o seu, e basta **uma pessoa**
publicar.

## Escolha um dos dois jeitos

| | Para quem | O que precisa |
|---|---|---|
| **[Na sua hospedagem, com PHP](php/README.md)** (recomendado) | já tem um site em uma hospedagem comum | PHP 8 e o gerenciador de arquivos dela |
| **[Na Cloudflare](#publicar-na-cloudflare)** | não tem hospedagem | conta grátis e Node.js no computador |

Os dois fazem a mesma coisa, com os mesmos limites, e o Pingo não percebe a diferença. As contas não passam de um para o
outro: para mudar, cada pessoa sai e entra de novo.

- Só visita quem foi convidado e aceitou. Os dois lados ficam na lista um do outro.
- O recado é um texto de uma linha. Ele aparece na tela e nunca vale como ordem para o Pingo.
- O resto do Pingo não precisa disto. Listas, agenda, voz e as outras funções para programadores continuam sem servidor.

## Publicar na Cloudflare

Você vai precisar de uma [conta grátis na Cloudflare](https://dash.cloudflare.com/sign-up) e do
[Node.js](https://nodejs.org) 22.19 ou mais novo. Rode os comandos na raiz do repositório, no PowerShell.

1. **Entre na sua conta.** O navegador abre e a Cloudflare pede para você autorizar:

   ```powershell
   npx wrangler@4 login
   ```

2. **Crie a senha do servidor.** Ela serve só para a primeira conta, a sua. Use uma senha longa, que não seja a de
   nenhum outro lugar. O que você digita não aparece na tela:

   ```powershell
   npm --prefix server run senha
   ```

   Se ele perguntar se deve criar um Worker chamado `pingo`, responda que sim.

3. **Publique:**

   ```powershell
   npm --prefix server run publicar
   ```

   Se for o seu primeiro Worker, ele pode pedir para você escolher um nome em `workers.dev`.

4. **Copie o endereço** que aparece no fim, parecido com `https://pingo.seu-nome.workers.dev`.

5. **No Pingo, abra a aba Dev** (Ctrl+Alt+P) e, em **Visita**, preencha o endereço, o seu nome e a senha do passo 2.

Para trocar a senha, repita o passo 2. Quem já entrou continua entrando.

## Convidar um amigo

1. Na aba **Dev**, crie um convite e mande o texto para a pessoa. Ele é o endereço do servidor com um código no fim.
2. Ela cola o convite na aba **Dev** do Pingo dela e escreve o nome. **Não precisa da senha**, nem de conta na Cloudflare.
3. Pronto: um já aparece na lista do outro. Escolha o amigo, escreva o recado e mande o seu Pingo.

Cada convite vale por **7 dias e para uma pessoa só**. Quem está com o convite entra, então mande em uma conversa
particular.

## Limites

| O quê | Limite |
|---|---|
| Nome | 24 letras |
| Recado | 140 letras, em uma linha |
| Amigos | 50 por pessoa |
| Convites abertos | 5; o sexto cancela o mais antigo |
| Visitas enviadas | uma a cada 5 segundos, 60 em 24 horas |
| Recados esperando | 20 por pessoa |

### Quanto custa na Cloudflare

Nada, dentro do plano grátis da Cloudflare, que inclui os Durable Objects com SQLite usados aqui. Em dezembro de 2026
ele dava 100 mil pedidos por dia ao Worker e outros 100 mil aos Durable Objects. Se passar disso, os pedidos falham até
a virada do dia (meia-noite em UTC, 21h em Brasília) e as visitas esperam. Confira os números atuais na página de
[limites do Workers](https://developers.cloudflare.com/workers/platform/limits/) e na de
[preços dos Durable Objects](https://developers.cloudflare.com/durable-objects/platform/pricing/).

## O que ele guarda

Vale para os dois jeitos. O que muda no PHP está no [guia dele](php/README.md#quem-consegue-ler-o-quê).

| Dado | Por quanto tempo |
|---|---|
| Seu nome e a lista de amigos | até você sair |
| Recados | até o Pingo da pessoa confirmar que recebeu |
| Códigos dos convites | até serem usados; os vencidos saem quando você cria outro |
| Horário das visitas que você enviou, sem o texto | as das últimas 24 horas; as antigas saem na visita seguinte |
| Resumo SHA-256 do segredo da sua conta | até você sair |

O segredo da conta é criado no servidor, entregue uma vez e fica só no seu computador, trancado pelo Windows. No servidor
sobra o resumo, que serve para conferir e não dá para desfazer.

> [!IMPORTANT]
> O caminho até o servidor é criptografado (HTTPS), mas os recados não são criptografados dentro dele: **o dono do
> servidor consegue ler os que ainda não foram entregues**. Entre só no servidor de quem você confia, e não mande senhas.

## Apagar

- **Só a sua conta:** na aba **Dev**, em **Visita**, escolha sair. O servidor apaga a sua caixa e tira você da lista dos
  amigos.
- **O servidor inteiro na Cloudflare**, com as contas de todos. Não dá para desfazer:

  ```powershell
  npx wrangler@4 delete --name pingo
  ```

  Depois, confira no [painel da Cloudflare](https://dash.cloudflare.com) se não sobrou nada em **Durable Objects**.

## Mexer no código

Ele não tem dependências para instalar.

| Para | Comando |
|---|---|
| Testar os dois | `npm --prefix server run teste` |
| Testar só o PHP, se o computador tiver um | `npm --prefix server run teste:php` |
| Rodar neste computador, na porta 8787 | `npm --prefix server run local` |

| Arquivo | O que faz |
|---|---|
| `src/caixa.ts` | a caixa de uma pessoa: amigos, convites, recados e limites |
| `src/rotas.ts` | os pedidos que o servidor aceita |
| `src/index.ts` | a ligação com a Cloudflare |
| `php/index.php` | os mesmos pedidos, em PHP com SQLite |
| `testes/casos.ts` | o que os dois precisam fazer igual |
| `wrangler.jsonc` | o nome e os ajustes da publicação |
