<?php
// Os ajustes do servidor da visita. Não preencha este arquivo: abra a página /saude do seu servidor,
// que ela monta o config.php pronto, com a sua senha embaralhada. Enquanto ele não existir, ninguém entra.

return [
    // O código que a página /saude cria a partir da sua senha. A senha de verdade não funciona aqui.
    'senha' => 'COLE-AQUI-O-CODIGO',

    // Onde fica o banco. O melhor lugar é fora da pasta pública (public_html, www ou htdocs).
    'banco' => dirname(__DIR__, 2) . '/pingo-dados/visita.sqlite',
];
