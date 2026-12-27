# Servidor da visita na sua hospedagem

Para quem já paga uma hospedagem comum, com PHP e gerenciador de arquivos. São três arquivos, sem nada para instalar: o
banco é um arquivo SQLite que o próprio servidor cria.

**A hospedagem precisa ter** PHP 8.0 ou mais novo com a extensão `pdo_sqlite`, que costuma já vir ligada, e HTTPS (o
cadeado no navegador). Não precisa de terminal, MySQL nem tarefa agendada.

## Colocar no ar

Os nomes dos botões abaixo são os do cPanel. Em outros painéis eles mudam um pouco.

1. **Abra o Gerenciador de arquivos** e entre em `public_html` (em alguns lugares, `www` ou `htdocs`).

2. **Crie uma pasta** chamada `pingo` e entre nela.

3. **Envie dois arquivos** desta pasta: `index.php` e `.htaccess`. O segundo começa com ponto e fica escondido depois de
   enviado. Para vê-lo, use **Configurações > Mostrar arquivos ocultos**.

4. **Abra no navegador** `https://seu-site.com.br/pingo/saude`. Escolha uma senha com pelo menos 12 letras, que não seja
   a de nenhum outro lugar, e clique em **Montar o config.php**. Guarde a senha: você vai usá-la no passo 7.

5. **Crie o arquivo `config.php`** na mesma pasta, com **+ Arquivo**. Clique nele com o botão direito, escolha **Editar**,
   cole o texto inteiro que a página mostrou e salve.

6. **Abra a página do passo 4 de novo.** Ela precisa dizer **Tudo certo** nos três itens. Copie o endereço que aparece
   embaixo.

7. **No Pingo, abra a aba Dev** (Ctrl+Alt+P) e, em **Visita > Eu mesmo hospedo o servidor**, preencha o endereço, o seu
   nome e a senha.

O `config.exemplo.php` só mostra como o arquivo fica. Não precisa enviar.

## Se algo não der certo

| O que aparece | O que fazer |
|---|---|
| Precisa do PHP 8.0 | No painel, em **Selecionar versão do PHP** ou **MultiPHP**, troque a versão da pasta ou do site |
| Falta ligar a extensão `pdo_sqlite` | Na mesma tela, em **Extensões**, marque `pdo_sqlite` |
| Só atende por HTTPS | Troque `http` por `https` no endereço. Se não abrir, ligue o SSL grátis no painel |
| Página não encontrada (404) | A hospedagem não usa o `mod_rewrite`. Tente `https://seu-site.com.br/pingo/index.php/saude`; o endereço que aparece ali também serve no Pingo |
| Erro 500 em tudo, logo depois de enviar | Apague do `.htaccess` a linha `Options -Indexes` |
| A hospedagem escondeu a chave | Confira se o `.htaccess` está mesmo na pasta. Se estiver, peça ao suporte para o cabeçalho `Authorization` chegar ao PHP |
| Não conseguiu abrir o banco | Confira a linha `'banco'` do `config.php`. O PHP precisa poder gravar na pasta escrita ali |
| A mudança no `config.php` não aparece | Espere um minuto: algumas hospedagens guardam a versão antiga por um tempo |

O motivo exato dos erros fica no registro de erros do PHP, no painel. Nele não entram nomes, recados nem senhas.

## Convidar um amigo

1. Na aba **Dev**, crie um convite e mande o texto para a pessoa, em uma conversa particular.
2. Ela cola o convite na aba **Dev** do Pingo dela e escreve o nome. **Não precisa da senha.**

Cada convite vale por 7 dias e para uma pessoa só. Os outros limites, como o de letras e o de visitas por dia, são os
[mesmos dos dois servidores](../README.md#limites).

## Quanto pesa na hospedagem

Com a visita ligada, cada Pingo pergunta se chegou recado **uma vez por minuto**. Com um jogo em tela cheia, a cada 5
minutos. Dá no máximo:

| Pessoas | Computador ligado 8 h | Ligado o dia todo |
|---|---|---|
| 1 | 480 pedidos por dia | 1.440 |
| 5 | 2.400 | 7.200 |
| 10 | 4.800 | 14.400 |

Cada um é uma leitura curta no banco: levou 5 milésimos de segundo no teste, em um computador comum. Um grupo de amigos
cabe em qualquer plano, mas confira se o seu tem limite de visitas ou de processos por dia.

## Quem consegue ler o quê

- **Quem tem acesso à hospedagem consegue ler os recados que ainda não foram entregues**, além dos nomes e de quem é amigo
  de quem. Isso inclui você, a empresa de hospedagem e as cópias de segurança dela. Não mande senhas nos recados.
- Depois que o Pingo da pessoa confirma que recebeu, o recado é apagado do banco. Uma cópia de segurança feita antes
  disso ainda pode ter o texto.
- A senha do servidor, o segredo de cada conta e os convites não ficam no banco nem no `config.php`: só um resumo deles,
  que serve para conferir.
- O endereço de internet de quem erra a senha fica embaralhado e some em 15 minutos. Mas a hospedagem costuma ter o
  registro de acessos dela, com o endereço e o horário de todos os pedidos, sem o texto.
- De fora, ninguém baixa o banco nem o `config.php`. Sempre que dá, o banco fica fora da pasta do site. Quando não dá, ele
  fica em `pingo/dados`, com nome sorteado e acesso barrado pelo `.htaccess`. Se a hospedagem usa **nginx sem Apache**, o
  `.htaccess` não vale nada: só use se a página de saúde disser que o banco está **fora da pasta do site**.

Depois de 10 senhas ou convites errados em 15 minutos, aquele endereço de internet não entra mais até esse tempo passar.
Quem já tem conta continua recebendo e mandando visitas, mesmo na mesma rede.

## Trocar a senha

Apague o `config.php`, mas antes **copie a linha `'banco'`** dele. Refaça os passos 4 e 5 e, no arquivo novo, troque a linha
`'banco'` pela que você copiou. Sem isso, ele começa um banco vazio. Quem já entrou continua entrando.

## Atualizar

Envie de novo o `index.php` e o `.htaccess`, por cima dos antigos. **Não mexa no `config.php` nem na pasta do banco.**
Depois, abra a página de saúde para conferir.

## Apagar

- **Só a sua conta:** na aba **Dev**, em **Visita**, escolha sair. O servidor apaga a sua caixa e tira você da lista dos
  amigos.
- **O servidor inteiro**, com as contas de todos: apague a pasta `pingo` e a pasta `pingo-dados`, que fica ao lado de
  `public_html`. Esvazie também a lixeira do gerenciador de arquivos. Não dá para desfazer.

## Mexer no código

| Para | Comando |
|---|---|
| Testar, com o PHP e o Apache que o computador já tiver | `npm --prefix server run teste:php` |
| Rodar neste computador, com a senha `senha-de-teste` | `npm --prefix server run local:php` |

Os testes procuram o PHP e o Apache do Laragon e do XAMPP. Para usar outros, diga o programa em `PINGO_PHP` e a pasta em
`PINGO_APACHE`. Eles rodam com ajustes próprios, em outra porta, e não mexem no que já estiver ligado.

Os casos em `testes/casos.ts` valem para os dois servidores. Ao mudar um pedido, mude nos dois.
