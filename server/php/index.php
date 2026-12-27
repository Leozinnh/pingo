<?php
// O servidor da visita em uma hospedagem comum: PHP 8 e SQLite, sem mais nada para instalar.
// Atende os mesmos pedidos da versão da Cloudflare (../src/rotas.ts): o Pingo não sabe com qual está falando.
// A sintaxe serve até no PHP 7.4, para ele conseguir explicar que falta o 8.

const NOME = 24;
const RECADO = 140;
const AMIGOS = 50;
const CONVITES = 5;
const RECADOS = 20;
const POR_DIA = 60;
const CORPO = 4096;
/** Senhas e convites errados que um endereço pode tentar neste tempo. */
const TENTATIVAS = 10;
const ESPERA = 15 * 60 * 1000;
/** Uma visita a cada tantos milissegundos. */
const ENTRE = 5000;
const DIA = 24 * 3600 * 1000;
const VALE_CONVITE = 7 * DIA;

/** Um "não" com a explicação que a pessoa vai ler. O Pingo mostra até 120 letras. */
class Recusa extends Exception
{
}

// O que um arquivo de ajustes escrever sem querer não pode ir na resposta.
ob_start();
ini_set('display_errors', '0');
ini_set('log_errors', '1');
header_remove('X-Powered-By');
set_error_handler(function ($tipo, $texto, $arquivo, $linha) {
    if (error_reporting() & $tipo) {
        throw new ErrorException($texto, 0, $tipo, $arquivo, $linha);
    }
    return true;
});
register_shutdown_function(function () {
    $erro = error_get_last();
    if ($erro && ($erro['type'] & (E_ERROR | E_PARSE | E_CORE_ERROR | E_COMPILE_ERROR))) {
        responder(500, ['erro' => 'O servidor tropeçou. Tente de novo.']);
    }
});

try {
    atender();
} catch (Recusa $nao) {
    responder($nao->getCode(), ['erro' => $nao->getMessage()]);
} catch (Throwable $erro) {
    error_log('Pingo: ' . get_class($erro) . ' na linha ' . $erro->getLine() . ': ' . $erro->getMessage());
    responder(500, ['erro' => 'O servidor tropeçou. Tente de novo.']);
}

function atender(): void
{
    if (PHP_VERSION_ID < 80000) {
        throw new Recusa('Este servidor precisa do PHP 8.0 ou mais novo. Troque a versão no painel da hospedagem.', 503);
    }
    if (!seguro()) {
        throw new Recusa('Este servidor só atende por HTTPS.', 403);
    }
    $onde = onde();
    $ler = in_array($_SERVER['REQUEST_METHOD'], ['GET', 'HEAD'], true);
    if ($onde === 'saude' && ($ler || !pronto())) {
        saude();
        return;
    }
    ajustes();
    if ($_SERVER['REQUEST_METHOD'] !== 'POST') {
        throw new Recusa('Aqui moram as visitas do Pingo.', 404);
    }
    responder(200, fazer($onde, ler_corpo()));
}

function responder(int $numero, $corpo): void
{
    enviar($numero, 'application/json', json_encode($corpo, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
}

function enviar(int $numero, string $tipo, string $texto): void
{
    while (ob_get_level()) {
        ob_end_clean();
    }
    if (!headers_sent()) {
        http_response_code($numero);
        header("Content-Type: $tipo; charset=utf-8");
        header('Cache-Control: no-store');
        header('X-Content-Type-Options: nosniff');
    }
    echo $texto;
}

// O pedido.

/** Por HTTPS, ou de dentro deste mesmo computador, para testar. */
function seguro(): bool
{
    $https = strtolower($_SERVER['HTTPS'] ?? '');
    $aqui = in_array($_SERVER['REMOTE_ADDR'] ?? '', ['127.0.0.1', '::1'], true)
        && preg_match('/^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/D', $_SERVER['HTTP_HOST'] ?? '');
    return ($https !== '' && $https !== 'off')
        || ($_SERVER['SERVER_PORT'] ?? '') === '443'
        // Quando a hospedagem põe outro servidor na frente, ele conta por aqui como a pessoa chegou.
        || strncasecmp($_SERVER['HTTP_X_FORWARDED_PROTO'] ?? '', 'https', 5) === 0
        || $aqui;
}

/** O que vem depois da pasta do servidor, com ou sem `index.php` no meio. */
function onde(): string
{
    $caminho = rawurldecode(explode('?', $_SERVER['REQUEST_URI'] ?? '')[0]);
    $programa = $_SERVER['SCRIPT_NAME'] ?? '';
    foreach ([$programa, rtrim(str_replace('\\', '/', dirname($programa)), '/')] as $base) {
        if (strncmp($caminho, "$base/", strlen($base) + 1) === 0) {
            return substr($caminho, strlen($base) + 1);
        }
    }
    return substr($_SERVER['PATH_INFO'] ?? '', 1);
}

/** Dependendo da hospedagem, o cabeçalho muda de nome ou só aparece na lista completa. */
function autorizacao(): string
{
    $todos = $_SERVER;
    foreach (function_exists('getallheaders') ? getallheaders() : [] as $nome => $valor) {
        if (strtolower($nome) === 'authorization') {
            $todos['HTTP_AUTHORIZATION'] = $valor;
        }
    }
    foreach (preg_grep('/^(REDIRECT_)*HTTP_AUTHORIZATION$/D', array_keys($todos)) as $nome) {
        if (trim($todos[$nome]) !== '') {
            return trim($todos[$nome]);
        }
    }
    return '';
}

function ler_corpo(): array
{
    // Cada letra das que contam ocupa no máximo 3 bytes.
    $texto = (string) file_get_contents('php://input', false, null, 0, CORPO * 3 + 1);
    // Conta como o JavaScript: os emojis, de 4 bytes, valem por dois.
    $letras = strlen($texto) - preg_match_all('/[\x80-\xBF]/', $texto) + preg_match_all('/[\xF0-\xF7]/', $texto);
    if ($letras > CORPO || strlen($texto) > CORPO * 3) {
        throw new Recusa('Isso é grande demais.', 413);
    }
    $corpo = json_decode($texto, true, CORPO, JSON_INVALID_UTF8_SUBSTITUTE);
    if (!is_array($corpo)) {
        throw new Recusa('Não entendi esse pedido.', 400);
    }
    return $corpo;
}

/** Um valor do pedido como texto. O que não é texto nem número vira vazio. */
function texto($valor): string
{
    return is_string($valor) || is_int($valor) || is_float($valor) ? (string) $valor : '';
}

/** Um texto de uma linha só, sem sinais invisíveis. */
function limpar($valor, int $maximo): string
{
    if (!is_string($valor)) {
        return '';
    }
    $trocas = [
        '/^.{2000}\K.*/su' => '',
        '/[\x{200B}-\x{200F}\x{202A}-\x{202E}\x{2060}-\x{206F}\x{FEFF}]/u' => '',
        '/[\x{00}-\x{20}\x{7F}-\x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}]+/u' => ' ',
    ];
    $simples = trim((string) preg_replace(array_keys($trocas), $trocas, $valor), ' ');
    preg_match("/^.{0,$maximo}/su", $simples, $comeco);
    return $comeco[0] ?? '';
}

// Os pedidos.

function fazer(string $onde, array $corpo)
{
    if ($onde === 'entrar') {
        return entrar($corpo);
    }
    // Aqui não há limite de tentativas: o segredo tem 40 letras sorteadas, e ninguém o acerta chutando.
    if (!preg_match('/^Bearer ([a-z0-9]{12})\.([a-z0-9]+)$/D', autorizacao(), $partes)) {
        throw new Recusa('Entre de novo no servidor.', 401);
    }
    [, $id, $segredo] = $partes;
    $conta = consultar('SELECT segredo FROM contas WHERE id = ?', $id)->fetch();
    if (!$conta) {
        throw new Recusa('Essa conta não existe mais.', 401);
    }
    if (!hash_equals($conta['segredo'], hash('sha256', $segredo))) {
        throw new Recusa('Segredo errado.', 401);
    }
    switch ($onde) {
        case 'caixa':
            return caixa($id, $corpo['lido'] ?? 0);
        case 'convidar':
            return ['convite' => $id . '.' . convidar($id)];
        case 'aceitar':
            return ['amigos' => com_convite($corpo['convite'] ?? '', $id, function ($amigo) use ($id) {
                juntar($id, $amigo);
                return amigos($id);
            })];
        case 'visitar':
            visitar($id, texto($corpo['para'] ?? ''), limpar($corpo['recado'] ?? '', RECADO));
            return new stdClass();
        case 'tirar':
            return ['amigos' => tirar($id, texto($corpo['amigo'] ?? ''))];
        case 'sair':
            // O banco apaga junto os recados, os convites e o lugar nas listas dos amigos.
            de_uma_vez(function () use ($id) {
                consultar('DELETE FROM contas WHERE id = ?', $id);
            });
            return new stdClass();
        default:
            throw new Recusa('Não conheço esse pedido.', 404);
    }
}

/** Uma conta nova: com a senha do dono, ou com o convite de quem já está aqui. */
function entrar(array $corpo): array
{
    $nome = limpar($corpo['nome'] ?? '', NOME);
    if ($nome === '') {
        throw new Recusa('Falta o seu nome.', 400);
    }
    [$id, $segredo] = [sorteio(12), sorteio(40)];
    $criar = function () use ($id, $nome, $segredo) {
        consultar('INSERT INTO contas (id, nome, segredo) VALUES (?, ?, ?)', $id, $nome, hash('sha256', $segredo));
    };
    $convite = $corpo['convite'] ?? '';
    if ($convite) {
        $amigos = com_convite($convite, $id, function ($amigo) use ($id, $criar) {
            $criar();
            juntar($id, $amigo);
            return amigos($id);
        });
    } else {
        $tentativa = tentar();
        if (!password_verify(texto($corpo['senha'] ?? ''), ajustes()['senha'])) {
            throw new Recusa('A senha do servidor não é essa.', 403);
        }
        de_uma_vez(function () use ($criar, $tentativa) {
            acertou($tentativa);
            $criar();
        });
        $amigos = [];
    }
    return ['id' => $id, 'segredo' => $segredo, 'amigos' => $amigos];
}

/** Gasta o convite e faz o resto na mesma hora: se algo falhar, ele continua valendo. */
function com_convite($convite, string $eu, callable $fazer): array
{
    [$id, $codigo] = explode('.', texto($convite) . '.');
    if ($id === $eu) {
        throw new Recusa('Esse convite é seu: mande para um amigo.', 400);
    }
    $tentativa = tentar();
    return de_uma_vez(function () use ($id, $codigo, $fazer, $tentativa) {
        $gastos = consultar(
            'DELETE FROM convites WHERE dono = ? AND codigo = ? AND ate > ?',
            $id,
            hash('sha256', $codigo),
            agora()
        );
        if ($gastos->rowCount() !== 1) {
            throw new Recusa('Esse convite não vale mais. Peça outro.', 403);
        }
        acertou($tentativa);
        return $fazer($id);
    });
}

function convidar(string $id): string
{
    $codigo = sorteio(16);
    de_uma_vez(function () use ($id, $codigo) {
        varrer();
        // O sexto cancela o mais antigo.
        consultar(
            'DELETE FROM convites WHERE dono = ? AND numero NOT IN
                (SELECT numero FROM convites WHERE dono = ? ORDER BY numero DESC LIMIT ' . (CONVITES - 1) . ')',
            $id,
            $id
        );
        $resumo = hash('sha256', $codigo);
        consultar('INSERT INTO convites (dono, codigo, ate) VALUES (?, ?, ?)', $id, $resumo, agora() + VALE_CONVITE);
    });
    return $codigo;
}

function amigos(string $id): array
{
    return consultar(
        'SELECT c.id, c.nome FROM amigos a JOIN contas c ON c.id = a.amigo WHERE a.dono = ? ORDER BY a.numero',
        $id
    )->fetchAll();
}

/** Um entra na lista do outro. */
function juntar(string $eu, string $amigo): void
{
    foreach ([[$eu, $amigo], [$amigo, $eu]] as [$dono, $outro]) {
        consultar('DELETE FROM amigos WHERE dono = ? AND amigo = ?', $dono, $outro);
        if (consultar('SELECT count(*) FROM amigos WHERE dono = ?', $dono)->fetchColumn() >= AMIGOS) {
            throw new Recusa('A lista vai até ' . AMIGOS . ' amigos.', 409);
        }
        consultar('INSERT INTO amigos (dono, amigo) VALUES (?, ?)', $dono, $outro);
    }
}

/** Os dois saem da lista um do outro, e os recados que não chegaram vão embora. */
function tirar(string $eu, string $amigo): array
{
    return de_uma_vez(function () use ($eu, $amigo) {
        foreach ([[$eu, $amigo], [$amigo, $eu]] as [$dono, $outro]) {
            consultar('DELETE FROM amigos WHERE dono = ? AND amigo = ?', $dono, $outro);
            consultar('DELETE FROM recados WHERE dono = ? AND de = ?', $dono, $outro);
        }
        return amigos($eu);
    });
}

function visitar(string $eu, string $para, string $recado): void
{
    if ($recado === '') {
        throw new Recusa('O recado está vazio.', 400);
    }
    $coube = de_uma_vez(function () use ($eu, $para, $recado) {
        if (!consultar('SELECT 1 FROM amigos WHERE dono = ? AND amigo = ?', $eu, $para)->fetch()) {
            throw new Recusa('Vocês não são amigos no Pingo.', 403);
        }
        varrer();
        $enviadas = 'SELECT count(*) FROM enviadas WHERE dono = ? AND quando > ?';
        if (consultar($enviadas, $eu, agora() - ENTRE)->fetchColumn() > 0) {
            throw new Recusa('Calma! Espere uns segundos entre uma visita e outra.', 429);
        }
        if (consultar($enviadas, $eu, agora() - DIA)->fetchColumn() >= POR_DIA) {
            throw new Recusa('Já foram muitas visitas hoje.', 429);
        }
        // Conta mesmo que não caiba na caixa do amigo.
        consultar('INSERT INTO enviadas (dono, quando) VALUES (?, ?)', $eu, agora());
        if (consultar('SELECT count(*) FROM recados WHERE dono = ?', $para)->fetchColumn() >= RECADOS) {
            return false;
        }
        consultar('UPDATE contas SET numero = numero + 1 WHERE id = ?', $para);
        consultar(
            'INSERT INTO recados (dono, numero, de, recado) SELECT id, numero, ?, ? FROM contas WHERE id = ?',
            $eu,
            $recado,
            $para
        );
        return true;
    });
    if (!$coube) {
        throw new Recusa('A caixa dessa pessoa está cheia.', 429);
    }
}

/** Entrega os recados. Só apaga os que o Pingo já disse que leu: sem nada para apagar, é só uma leitura. */
function caixa(string $id, $lido): array
{
    $lido = is_numeric($lido) ? (int) max(0, min($lido, 9e15)) : 0;
    $ficam = $lidos = [];
    $todos = consultar(
        'SELECT r.numero, c.nome, r.recado, r.de FROM recados r JOIN contas c ON c.id = r.de
            WHERE r.dono = ? ORDER BY r.numero',
        $id
    );
    foreach ($todos->fetchAll() as $recado) {
        // No PHP 8.0 os números do banco vêm como texto.
        $recado['numero'] = (int) $recado['numero'];
        if ($recado['numero'] > $lido) {
            $ficam[] = $recado;
        } else {
            $lidos[] = $recado;
        }
    }
    // Ninguém precisa agendar a limpeza: de vez em quando, uma consulta faz isso.
    if ($lidos || random_int(1, 200) === 1) {
        de_uma_vez(function () use ($id, $lido) {
            consultar('DELETE FROM recados WHERE dono = ? AND numero <= ?', $id, $lido);
            varrer();
        });
    }
    return ['recados' => $ficam, 'amigos' => amigos($id)];
}

// As tentativas.

/** Conta antes de conferir, para muitos pedidos ao mesmo tempo não passarem do limite. */
function tentar(): int
{
    // Quem tem IPv6 troca de endereço à vontade dentro da mesma rede: vale a rede.
    $ip = (string) @inet_pton($_SERVER['REMOTE_ADDR'] ?? '');
    // Embaralhado, para o banco não guardar o endereço de ninguém.
    $quem = hash_hmac('sha256', strlen($ip) === 16 ? substr($ip, 0, 8) : $ip, ajustes()['senha']);
    return de_uma_vez(function () use ($quem) {
        varrer();
        if (consultar('SELECT count(*) FROM tentativas WHERE quem = ?', $quem)->fetchColumn() >= TENTATIVAS) {
            throw new Recusa('Muitas tentativas erradas. Espere 15 minutos.', 429);
        }
        consultar('INSERT INTO tentativas (quem, quando) VALUES (?, ?)', $quem, agora());
        return (int) banco()->lastInsertId();
    });
}

function acertou(int $tentativa): void
{
    consultar('DELETE FROM tentativas WHERE numero = ?', $tentativa);
}

/** Joga fora o que venceu. */
function varrer(): void
{
    consultar('DELETE FROM convites WHERE ate <= ?', agora());
    consultar('DELETE FROM enviadas WHERE quando <= ?', agora() - DIA);
    consultar('DELETE FROM tentativas WHERE quando <= ?', agora() - ESPERA);
}

function agora(): int
{
    return (int) (microtime(true) * 1000);
}

function sorteio(int $letras): string
{
    $sorteado = '';
    while (strlen($sorteado) < $letras) {
        $sorteado .= 'abcdefghijkmnpqrstuvwxyz23456789'[random_int(0, 31)];
    }
    return $sorteado;
}

// Os ajustes e o banco.

function ajustes(): array
{
    static $ajustes;
    if ($ajustes) {
        return $ajustes;
    }
    if (!is_file(__DIR__ . '/config.php')) {
        throw new Recusa('Falta configurar este servidor. Abra a página /saude dele no navegador.', 503);
    }
    try {
        $lidos = require __DIR__ . '/config.php';
    } catch (ParseError $erro) {
        throw new Recusa('O config.php tem um erro de digitação na linha ' . $erro->getLine() . '.', 503);
    }
    $senha = is_array($lidos) ? $lidos['senha'] ?? '' : '';
    if (!is_string($senha) || !password_get_info($senha)['algo']) {
        throw new Recusa('Falta a senha no config.php. Abra a página /saude deste servidor.', 503);
    }
    if (!is_string($lidos['banco'] ?? null) || $lidos['banco'] === '') {
        throw new Recusa('Falta dizer no config.php onde fica o banco.', 503);
    }
    return $ajustes = $lidos;
}

function pronto(): bool
{
    try {
        return (bool) ajustes();
    } catch (Recusa $falta) {
        return false;
    }
}

function banco(): PDO
{
    static $bd;
    if ($bd) {
        return $bd;
    }
    if (!extension_loaded('pdo_sqlite')) {
        throw new Recusa('Falta ligar a extensão pdo_sqlite do PHP, no painel da hospedagem.', 503);
    }
    $arquivo = ajustes()['banco'];
    // Os outros clientes da mesma máquina não leem o que for criado aqui.
    umask(0077);
    try {
        if (!is_dir(dirname($arquivo)) && @mkdir(dirname($arquivo), 0700, true)) {
            // Só em pasta nova: em uma que já existia, isto poderia fechar o site de alguém.
            file_put_contents(dirname($arquivo) . '/.htaccess', "Require all denied\n");
        }
        $novo = new PDO('sqlite:' . $arquivo, null, null, [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
            // Segundos esperando a vez, quando dois pedidos chegam juntos.
            PDO::ATTR_TIMEOUT => 5,
        ]);
        // Com `secure_delete`, um recado apagado some do arquivo de verdade.
        $novo->exec('PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON');
        montar($novo);
    } catch (PDOException $erro) {
        error_log('Pingo: não abri o banco: ' . $erro->getMessage());
        throw new Recusa('O servidor não conseguiu abrir o banco dele. Confira o lugar escrito no config.php.', 503);
    }
    return $bd = $novo;
}

/** Cria as tabelas na primeira vez. */
function montar(PDO $bd): void
{
    $falta = function () use ($bd) {
        return (int) $bd->query('PRAGMA user_version')->fetchColumn() === 0;
    };
    if (!$falta()) {
        return;
    }
    // O WAL deixa ler enquanto outro escreve, mas há disco de hospedagem que não aceita.
    foreach (['WAL', 'DELETE'] as $modo) {
        try {
            $bd->query("PRAGMA journal_mode = $modo")->fetchAll();
        } catch (PDOException $erro) {
            // Fica no modo em que estava.
        }
        try {
            $bd->exec('BEGIN IMMEDIATE');
            if ($falta()) {
                $bd->exec('
                    CREATE TABLE contas (
                        id TEXT PRIMARY KEY, nome TEXT NOT NULL, segredo TEXT NOT NULL, numero INTEGER NOT NULL DEFAULT 0
                    );
                    CREATE TABLE amigos (
                        numero INTEGER PRIMARY KEY,
                        dono TEXT NOT NULL REFERENCES contas ON DELETE CASCADE,
                        amigo TEXT NOT NULL REFERENCES contas ON DELETE CASCADE,
                        UNIQUE (dono, amigo)
                    );
                    CREATE INDEX amigos_de ON amigos (amigo);
                    CREATE TABLE recados (
                        dono TEXT NOT NULL REFERENCES contas ON DELETE CASCADE,
                        numero INTEGER NOT NULL,
                        de TEXT NOT NULL REFERENCES contas ON DELETE CASCADE,
                        recado TEXT NOT NULL,
                        PRIMARY KEY (dono, numero)
                    );
                    CREATE INDEX recados_de ON recados (de);
                    CREATE TABLE convites (
                        numero INTEGER PRIMARY KEY,
                        dono TEXT NOT NULL REFERENCES contas ON DELETE CASCADE,
                        codigo TEXT NOT NULL,
                        ate INTEGER NOT NULL
                    );
                    CREATE INDEX convites_de ON convites (dono);
                    CREATE TABLE enviadas (
                        dono TEXT NOT NULL REFERENCES contas ON DELETE CASCADE, quando INTEGER NOT NULL
                    );
                    CREATE INDEX enviadas_de ON enviadas (dono);
                    CREATE TABLE tentativas (numero INTEGER PRIMARY KEY, quem TEXT NOT NULL, quando INTEGER NOT NULL);
                    PRAGMA user_version = 1;
                ');
            }
            $bd->exec('COMMIT');
            return;
        } catch (PDOException $erro) {
            desfazer($bd);
            $ultimo = $erro;
        }
    }
    throw $ultimo;
}

function consultar(string $pergunta, ...$valores): PDOStatement
{
    $pronta = banco()->prepare($pergunta);
    $pronta->execute($valores);
    return $pronta;
}

/** Tudo ou nada, e um pedido de cada vez. */
function de_uma_vez(callable $fazer)
{
    $bd = banco();
    $bd->exec('BEGIN IMMEDIATE');
    try {
        $feito = $fazer();
        $bd->exec('COMMIT');
        return $feito;
    } catch (Throwable $erro) {
        desfazer($bd);
        throw $erro;
    }
}

function desfazer(PDO $bd): void
{
    try {
        $bd->exec('ROLLBACK');
    } catch (PDOException $erro) {
        // O próprio SQLite já tinha desfeito.
    }
}

// A página de saúde.

/** Diz se está tudo certo. Antes de existir o config.php, monta um: ela só mostra o texto, quem grava é o dono. */
function saude(): void
{
    // A própria página pergunta isto, para saber se o cabeçalho com a chave das pessoas passa pela hospedagem.
    if (autorizacao() === 'Bearer teste') {
        responder(200, ['autorizacao' => true]);
        return;
    }
    if (!pronto()) {
        try {
            ajustes();
        } catch (Recusa $falta) {
            // Só o motivo: o resto da frase manda abrir esta página. Com 200, porque há hospedagem que troca as de erro.
            pagina(200, 'Falta configurar', preparar(explode('. ', $falta->getMessage())[0]));
        }
        return;
    }
    try {
        de_uma_vez('varrer');
    } catch (Recusa $falta) {
        pagina(503, 'Quase lá', '<p class="nao">' . e($falta->getMessage()) . '</p>');
        return;
    }
    $raiz = (realpath($_SERVER['DOCUMENT_ROOT'] ?? '') ?: __DIR__) . DIRECTORY_SEPARATOR;
    $fora = strncmp(realpath(ajustes()['banco']), $raiz, strlen($raiz)) !== 0;
    $caminho = rawurldecode(explode('?', $_SERVER['REQUEST_URI'])[0]);
    $endereco = servidor() . substr($caminho, 0, -strlen('/saude'));
    pagina(200, 'Tudo certo', '
        <ul>
            <li>Os ajustes estão certos.</li>
            <li>O banco abre e grava, ' . ($fora ? 'fora da pasta do site' : 'dentro da pasta do site, com acesso barrado') . '.</li>
            <li id="chave">Conferindo se a chave de cada pessoa passa…</li>
        </ul>
        <p>No Pingo, na aba <b>Dev</b>, em <b>Visita</b>, use este endereço:</p>
        <input readonly value="' . e($endereco) . '">', '
        const linha = document.getElementById("chave");
        fetch(location.pathname, { headers: { Authorization: "Bearer teste" } })
            .then((r) => r.json())
            .then(() => { linha.textContent = "A chave de cada pessoa passa."; })
            .catch(() => {
                linha.className = "nao";
                document.querySelector("h1").textContent = "Quase lá";
                linha.textContent = "A hospedagem escondeu a chave de cada pessoa. Confira se o arquivo .htaccess foi enviado.";
            });');
}

/** Pede a senha e devolve o texto do config.php. */
function preparar(string $falta): string
{
    $senha = is_string($_POST['senha'] ?? null) ? trim($_POST['senha']) : '';
    $aviso = '';
    if ($senha !== '') {
        // O embaralhador só olha os primeiros 72 bytes.
        if (strlen($senha) >= 12 && strlen($senha) <= 72 && strpos($senha, "\0") === false) {
            $texto = "<?php\nreturn [\n    'senha' => '" . password_hash($senha, PASSWORD_BCRYPT) . "',\n    'banco' => "
                . lugar_do_banco() . ",\n];\n";
            return '
                <p>Na mesma pasta do <b>index.php</b>, crie um arquivo chamado <b>config.php</b>, cole este texto inteiro e
                salve. Depois, abra esta página de novo.</p>
                <textarea readonly rows="6">' . e($texto) . '</textarea>
                <p>A sua senha não aparece aí, só um código que não dá para desfazer. Guarde a senha: você vai digitá-la uma
                vez no Pingo.</p>';
        }
        $aviso = '<p class="nao">Use uma senha de 12 a 72 letras.</p>';
    }
    return '
        <p class="nao">' . e(rtrim($falta, '.')) . '.</p>
        <p>Escolha a senha do servidor, com pelo menos 12 letras, que não seja a de nenhum outro lugar. Só você vai usar: os
        amigos entram por convite.</p>' . $aviso . '
        <form method="post">
            <input type="password" name="senha" minlength="12" maxlength="72" required autocomplete="new-password"
                aria-label="Senha do servidor">
            <button>Montar o config.php</button>
        </form>';
}

/** Um lugar fora da pasta pública, se der para gravar lá. Escrito a partir desta pasta, sem mostrar o caminho dela. */
function lugar_do_banco(): string
{
    $arquivo = '/visita-' . bin2hex(random_bytes(12)) . '.sqlite';
    $barras = function ($pasta) {
        return explode('/', rtrim(str_replace('\\', '/', (string) $pasta), '/'));
    };
    $aqui = $barras(__DIR__);
    $publicas = preg_grep('/^(public_html|httpdocs|htdocs|www|public|web)$/i', $aqui);
    // Um domínio extra pode morar em uma pasta com outro nome: aí vale a que o servidor diz que é a do site.
    $raiz = $barras(realpath($_SERVER['DOCUMENT_ROOT'] ?? ''));
    if (!$publicas && array_slice($aqui, 0, count($raiz)) === $raiz) {
        $publicas = [count($raiz) - 1 => ''];
    }
    foreach (array_keys($publicas) as $i) {
        if ($i > 1 && @is_writable(implode('/', array_slice($aqui, 0, $i)))) {
            return 'dirname(__DIR__, ' . (count($aqui) - $i) . ") . '/pingo-dados$arquivo'";
        }
    }
    return "__DIR__ . '/dados$arquivo'";
}

function servidor(): string
{
    $nome = $_SERVER['HTTP_HOST'] ?? '';
    $certo = preg_match('/^[a-z0-9.-]+(:\d+)?$/iD', $nome) ? $nome : 'endereco-do-seu-site';
    return (preg_match('/^(localhost|127\.0\.0\.1)(:|$)/', $certo) ? 'http://' : 'https://') . $certo;
}

function e(string $texto): string
{
    return htmlspecialchars($texto, ENT_QUOTES, 'UTF-8');
}

function pagina(int $numero, string $titulo, string $corpo, string $programa = ''): void
{
    $vez = base64_encode(random_bytes(16));
    header("Content-Security-Policy: default-src 'none'; style-src 'nonce-$vez'; script-src 'nonce-$vez'; "
        . "connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'");
    header('Referrer-Policy: no-referrer');
    enviar($numero, 'text/html', '<!doctype html>
<html lang="pt-BR">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<meta name="robots" content="noindex">
<title>Servidor da visita: ' . e($titulo) . '</title>
<style nonce="' . $vez . '">
    :root { color-scheme: light dark; }
    body { max-width: 38rem; margin: 3rem auto; padding: 0 1rem; font: 1rem/1.5 system-ui, sans-serif; }
    h1 { font-size: 1.5rem; }
    input, textarea { box-sizing: border-box; width: 100%; padding: .6rem; font: .9rem/1.5 ui-monospace, Consolas, monospace; }
    button { margin-top: .75rem; padding: .6rem 1rem; font: inherit; }
    .nao { font-weight: 600; color: light-dark(#b3261e, #ff8a80); }
</style>
<h1>' . e($titulo) . '</h1>
' . $corpo . '
<script nonce="' . $vez . '">' . $programa . '</script>
</html>
');
}
