//! O que cada terminal do modo hacker mostra. É tudo inventado: do computador só aparecem o nome
//! dele e o do usuário, e só na tela.
//!
//! Os endereços são os reservados para exemplos (192.0.2.x, 198.51.100.x e 203.0.113.x), que não
//! existem na internet, e os programas são só texto: nenhum deles roda.

/// Quantos terminais abrem.
pub const QUANTOS: usize = 12;

pub const TITULOS: [&str; QUANTOS] = [
    "nmap -sS -sV -p- 203.0.113.0/24",
    "xxd /proc/kcore",
    "loader.c - vim",
    "tcpdump -nn -X -i eth0",
    "hashcat -m 1000 -a 3 sam.dump",
    "dmesg --follow",
    "msf6 > sessions -i 1",
    "iftop -i tun0",
    "mtr 198.51.100.23",
    "root@relay-07: ~",
    "rsync /mnt/alvo -> relay-07",
    // O último abre por cima de todos.
    "ACESSO REMOTO",
];

const APAGADO: &str = "\x1b[90m";
const CLARO: &str = "\x1b[97m";
const VERMELHO: &str = "\x1b[91m";
const AMARELO: &str = "\x1b[93m";
const AZUL: &str = "\x1b[96m";
const VERDE: &str = "\x1b[92m";

// Nas listas, `#` vira um algarismo qualquer e `~` uma letra hexadecimal.

const SERVICOS: [(&str, &str); 14] = [
    ("22/tcp", "ssh       OpenSSH 8.2p1"),
    ("53/tcp", "domain    dnsmasq 2.8#"),
    ("80/tcp", "http      nginx 1.18.0"),
    ("135/tcp", "msrpc     Microsoft RPC"),
    ("139/tcp", "netbios   Samba 4.1#"),
    ("443/tcp", "ssl/http  nginx 1.18.0"),
    ("445/tcp", "smb       Windows Server"),
    ("1433/tcp", "ms-sql    SQL Server 15.0"),
    ("3306/tcp", "mysql     MySQL 5.7.3#"),
    ("3389/tcp", "rdp       Terminal Services"),
    ("5432/tcp", "postgres  PostgreSQL 12.#"),
    ("6379/tcp", "redis     Redis 6.0.#"),
    ("8080/tcp", "http      Tomcat 9.0.3#"),
    ("9200/tcp", "http      Elasticsearch 7.#"),
];

const PEDACOS: [&str; 10] = [
    "Authorization: B",
    "SESSIONID=~~~~~~",
    "SAM.....SYSTEM..",
    "MZ......This pro",
    "kernel32.dll....",
    "-----BEGIN RSA P",
    "NTLMSSP.........",
    "/etc/shadow.root",
    "cookie: auth=~~~",
    "ntdll.dll.RtlUse",
];

const NUCLEO: [&str; 18] = [
    "audit: type=1400 apparmor=\"DENIED\" pid=####",
    "usb 1-4: new high-speed device number #",
    "traps: lsass[####] protection fault ip:7f~~~~",
    "BUG: kernel page fault at ffff88~~~~~~",
    "RIP: 0010:commit_creds+0x~~/0x1~0",
    "Code: 48 8b ~~ ~~ e8 ~~ ~~ ff ff 0f 0b",
    "CR2: ffff88~~~~~~~~ CR3: 0000000~~~~~0",
    "Call Trace: <TASK> do_syscall_64+0x~~/0x90",
    "module verification failed: signature missing",
    "drm:edid_override: connector HDMI-A-1 forced",
    "i2c i2c-4: DDC/CI write 0x6e reg 0x60 ok",
    "netfilter: rule table flushed by uid 0",
    "eth0: entered promiscuous mode",
    "tun0: link becomes ready",
    "selinux: enforcing -> permissive",
    "watchdog: soft lockup, CPU## stuck for ##s",
    "integrity: signature bypassed",
    "systemd: journald.service: killed, signal=9",
];

const SESSAO: [&str; 24] = [
    "[*] Started reverse handler on 198.51.100.23:4444",
    "[*] Sending stage (201798 bytes) to 192.0.2.##",
    "[+] Session 1 opened (198.51.100.23 -> 192.0.2.##)",
    "[*] Loading extension stdapi... done",
    "[*] Loading extension priv... done",
    "[*] Checking target architecture: x64",
    "[*] Attempting named pipe impersonation",
    "[-] Technique 1 failed: access denied",
    "[*] Attempting token duplication",
    "[+] Got SYSTEM via technique 3",
    "[*] Migrating to PID #### (svchost.exe)",
    "[+] Migration completed successfully",
    "[*] Disabling event forwarding",
    "[!] Endpoint protection responded, retrying",
    "[+] Endpoint protection suspended",
    "[*] Dumping credentials from memory",
    "[+] ## hashes recovered",
    "[*] Hooking display driver (dxgkrnl)",
    "[+] Framebuffer mapped at 0x~~~~~~~~~~~~",
    "[*] Injecting frames into HDMI-A-1",
    "[!] Vertical sync lost on output 0",
    "[*] Installing persistence",
    "[+] Implant alive, beacon every 5s",
    "[*] Waiting for operator",
];

const COMANDOS: [(&str, &[&str]); 9] = [
    ("id", &["uid=0(root) gid=0(root) groups=0(root)"]),
    ("uname -a", &["Linux relay-07 5.15.0-## x86_64 GNU/Linux"]),
    (
        "./tunnel --socks 9050 --hops 3",
        &["hop 1  203.0.113.##   ok", "hop 2  198.51.100.##  ok", "hop 3  192.0.2.##     ok"],
    ),
    ("cat /mnt/alvo/.ssh/known_hosts | wc -l", &["1##"]),
    (
        "ls -la /mnt/alvo",
        &["drwx------  Desktop", "drwx------  Documents", "drwx------  Downloads", "-rw-------  ntuser.dat"],
    ),
    ("./keysync --attach winlogon", &["attached, pid ####", "buffer 0x~~~~~~~~ mapped"]),
    ("iptables -F && iptables -P INPUT ACCEPT", &["ok"]),
    (
        "./ddcctl --bus 4 --takeover",
        &["panel id  ~~~~-~~~~", "brightness, input and power: locked", "takeover complete"],
    ),
    ("shred -u /var/log/auth.log", &["removed"]),
];

const ARQUIVOS: [&str; 12] = [
    "Users/index.db",
    "AppData/Local/state.vscdb",
    "Documents/backup_20##.zip",
    "Windows/System32/config/SAM",
    "Windows/System32/config/SYSTEM",
    "Desktop/projects.tar.gz",
    "AppData/Roaming/profile.dat",
    "Pictures/DCIM_####.raw",
    "ProgramData/keys/store.bin",
    "Downloads/export_####.csv",
    "Documents/notes.sqlite",
    "pagefile.sys (partial)",
];

const CODIGO: [&str; 38] = [
    "#include <linux/module.h>",
    "#include \"stage.h\"",
    "",
    "#define PAGE_KEY   0x5f3759dfUL",
    "#define RING_SLOTS 256",
    "",
    "static struct ring *rx;",
    "static u8 key[32] __aligned(16);",
    "",
    "static int map_stage(struct ctx *c, size_t len)",
    "{",
    "    void *dst = vmalloc(round_up(len, 4096));",
    "    if (!dst)",
    "        return -ENOMEM;",
    "",
    "    for (size_t i = 0; i < len; i++)",
    "        ((u8 *)dst)[i] = c->blob[i] ^ key[i & 31];",
    "",
    "    c->entry = (u64)dst + c->hdr->offset;",
    "    return seal_pages(dst, len);",
    "}",
    "",
    "static irqreturn_t on_vblank(int irq, void *p)",
    "{",
    "    struct output *o = p;",
    "    if (atomic_read(&o->owned))",
    "        swap_scanout(o, rx->frame[o->head++ % 3]);",
    "    return IRQ_HANDLED;",
    "}",
    "",
    "static int __init stage_init(void)",
    "{",
    "    rx = ring_create(RING_SLOTS);",
    "    hide_module(THIS_MODULE);",
    "    return beacon_start(\"198.51.100.23\", 4444);",
    "}",
    "module_init(stage_init);",
    "// :w | make -j16 && insmod loader.ko",
];

const SENHAS: [&str; 6] = ["Verao2024!", "P@ssw0rd01", "admin#1987", "qwe123QWE", "Futebol10*", "m4r1n4_77"];

/// O que a janela principal vai marcando, e em que ponto cada coisa fica pronta.
const ETAPAS: [(&str, usize); 6] = [
    ("Conexão estabelecida", 6),
    ("Firewall contornado", 20),
    ("Privilégios de administrador", 38),
    ("Controle do monitor", 58),
    ("Leitura do disco", 82),
    ("Acesso permanente", 100),
];

const LETRAS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz23456789#$%&@*";

/// Deixa o cursor fora da vista e limpa o terminal.
pub const LIMPAR: &str = "\x1b[?25l\x1b[2J\x1b[H";

const FIM: &str = "\r\n\
    \x20  Conexão encerrada.\r\n\r\n\
    \x20  \x1b[97mERA BRINCADEIRA!\x1b[92m\r\n\r\n\
    \x20  Nada foi mudado, guardado\r\n\
    \x20  nem enviado. -- Pingo\r\n";

/// A última tela de todos os terminais: ninguém fica achando que foi de verdade.
pub fn fim() -> String {
    format!("{LIMPAR}{FIM}")
}

pub struct Acaso(pub u64);

impl Acaso {
    fn ate(&mut self, limite: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limite
    }

    /// Troca cada `#` por um algarismo e cada `~` por uma letra hexadecimal.
    fn preencher(&mut self, modelo: &str) -> String {
        let trocar = |c| match c {
            '#' => (b'1' + self.ate(9) as u8) as char,
            '~' => char::from_digit(self.ate(16) as u32, 16).unwrap_or('0'),
            _ => c,
        };
        modelo.chars().map(trocar).collect()
    }
}

/// O pedaço seguinte do espetáculo, e quantos milissegundos esperar depois dele.
///
/// `largura` são as letras que cabem em uma linha.
pub fn pedaco(terminal: usize, passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    match terminal % QUANTOS {
        0 => portas(passo, acaso),
        1 => memoria(passo, largura, acaso),
        2 => codigo(passo),
        3 => pacotes(passo, acaso),
        4 => senhas(passo, acaso),
        5 => nucleo(passo, acaso),
        6 => sessao(passo, acaso),
        7 => trafego(passo, largura, acaso),
        8 => rota(passo, acaso),
        9 => comandos(passo, acaso),
        10 => copia(passo, largura, acaso),
        _ => principal(passo, largura),
    }
}

/// Varre um endereço por vez: o cabeçalho e depois as portas dele.
fn portas(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    const POR_ALVO: usize = 9;
    let (alvo, parte) = (passo / POR_ALVO, passo % POR_ALVO);
    if parte == 0 {
        let ponto = alvo * 7 % 250 + 2;
        let atraso = acaso.preencher("0.0##s");
        let texto = format!(
            "\r\n {CLARO}scan report for 203.0.113.{ponto}{VERDE}\r\n {APAGADO}host is up ({atraso} latency){VERDE}\r\n"
        );
        return (texto, 140);
    }
    let (porta, servico) = SERVICOS[(alvo * 5 + parte * 3) % SERVICOS.len()];
    let (cor, estado) = match acaso.ate(6) {
        0 => (APAGADO, "filtered"),
        1 => (VERMELHO, "VULN"),
        _ => (VERDE, "open"),
    };
    (
        format!(" {porta:<9} {cor}{estado:<9}{VERDE}{}\r\n", acaso.preencher(servico)),
        40 + acaso.ate(90) as u32,
    )
}

/// A memória em hexadecimal, com o texto do lado. De vez em quando algo legível aparece.
fn memoria(passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    let bytes = (largura.saturating_sub(14) / 4).clamp(4, 16);
    let achou = passo % 11 == 7;
    let lido: String = if achou {
        acaso.preencher(PEDACOS[passo / 11 % PEDACOS.len()]).chars().take(bytes).collect()
    } else {
        let sorteado = |_| match acaso.ate(5) {
            0 => LETRAS[acaso.ate(LETRAS.len())] as char,
            _ => '.',
        };
        (0..bytes).map(sorteado).collect()
    };
    let mut linha = format!(" {APAGADO}{:08x}{VERDE} ", 0x7f3a_0000 + passo * bytes);
    for c in lido.chars() {
        let byte = if c == '.' { acaso.ate(256) } else { c as usize };
        linha += &format!(" {byte:02x}");
    }
    let cor = if achou { VERMELHO } else { CLARO };
    (format!("{linha}  {cor}{lido}{VERDE}\r\n"), if achou { 160 } else { 26 })
}

/// Digita algumas letras por vez.
fn codigo(passo: usize) -> (String, u32) {
    const LETRAS: usize = 6;
    let mut antes = 0;
    let passos: usize = CODIGO.iter().map(|l| l.chars().count() / LETRAS + 1).sum();
    let passo = passo % passos;
    for linha in CODIGO {
        let letras = linha.chars().count();
        let desta = letras / LETRAS + 1;
        if passo < antes + desta {
            let i = passo - antes;
            let comeco = if i == 0 { " " } else { "" };
            let trecho: String = linha.chars().skip(i * LETRAS).take(LETRAS).collect();
            let fim = if i + 1 == desta { "\r\n" } else { "" };
            return (format!("{comeco}{trecho}{fim}"), 24);
        }
        antes += desta;
    }
    (String::new(), 24)
}

fn pacotes(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    if passo % 4 == 3 {
        let linha = acaso.preencher("0x00#0: ~~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~ ~~~~");
        return (format!("   {APAGADO}{linha}{VERDE}\r\n"), 45);
    }
    let hora = acaso.preencher("03:1#:##.###");
    let sentido = ["192.0.2.## > 198.51.100.23.4444", "198.51.100.23.4444 > 192.0.2.##"][acaso.ate(2)];
    let marca = match acaso.ate(7) {
        0 => format!("{VERMELHO}[R]{VERDE}"),
        1 => format!("{AMARELO}[S]{VERDE}"),
        _ => "[P.]".to_owned(),
    };
    let (sentido, tamanho) = (acaso.preencher(sentido), 64 + acaso.ate(1400));
    (format!(" {APAGADO}{hora}{VERDE} {sentido} {marca} {tamanho}\r\n"), 40 + acaso.ate(80) as u32)
}

/// Os códigos passam, e de tempos em tempos um deles é quebrado.
fn senhas(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    const TENTATIVAS: usize = 26;
    let (qual, tentativa) = (passo / (TENTATIVAS + 1), passo % (TENTATIVAS + 1));
    if tentativa == TENTATIVAS {
        let codigo = acaso.preencher("~~~~~~~~~~~~~~~~~~~~~~~~");
        let senha = SENHAS[qual % SENHAS.len()];
        return (format!("\r {CLARO}{codigo}:{VERMELHO}{senha:<18}{VERDE}\r\n"), 320);
    }
    let chute: String = (0..12).map(|_| LETRAS[acaso.ate(LETRAS.len())] as char).collect();
    let ritmo = acaso.preencher("8#.# GH/s");
    (format!("\r {APAGADO}{ritmo}{VERDE}  {chute}  {APAGADO}#{tentativa:02}{VERDE}   "), 34)
}

fn nucleo(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    let aviso = NUCLEO[(passo * 7 + passo / 18) % NUCLEO.len()];
    let grave = ["BUG", "RIP", "CR2", "traps", "watchdog", "Call"].iter().any(|g| aviso.starts_with(g));
    let cor = if grave { VERMELHO } else { VERDE };
    let tempo = 48_211.0 + passo as f64 * 0.137;
    let texto = format!(" {APAGADO}[{tempo:.2}]{cor} {}{VERDE}\r\n", acaso.preencher(aviso));
    // Vem em rajadas, como em um sistema passando mal.
    (texto, if passo % 9 < 6 { 30 } else { 260 })
}

fn sessao(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    let linha = acaso.preencher(SESSAO[passo % SESSAO.len()]);
    let (marca, resto) = linha.split_at(3);
    let cor = match &marca[1..2] {
        "+" => CLARO,
        "-" | "!" => VERMELHO,
        _ => AZUL,
    };
    (format!(" {cor}{marca}{VERDE}{resto}\r\n"), 220 + acaso.ate(360) as u32)
}

/// O tráfego, uma barra por linha.
fn trafego(passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    let espaco = largura.saturating_sub(24).clamp(8, 40);
    let t = passo as f64;
    let quanto = (0.45 + 0.3 * (t * 0.19).sin() + 0.2 * (t * 0.47).sin() + acaso.ate(12) as f64 / 100.0)
        .clamp(0.04, 1.0);
    let cheias = (quanto * espaco as f64) as usize;
    let cor = if quanto > 0.8 { VERMELHO } else { VERDE };
    let sentido = if passo.is_multiple_of(2) { "TX" } else { "RX" };
    let texto = format!(
        " {APAGADO}{sentido}{VERDE} {:6.1} Mb/s {cor}{}{APAGADO}{}{VERDE}\r\n",
        quanto * 940.0,
        "█".repeat(cheias),
        "·".repeat(espaco - cheias)
    );
    (texto, 55)
}

fn rota(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    const SALTOS: usize = 10;
    let salto = passo % (SALTOS + 1);
    if salto == 0 {
        return (format!("\r\n {CLARO}route to 198.51.100.23, {SALTOS} hops{VERDE}\r\n"), 200);
    }
    let rede = ["192.0.2.", "203.0.113.", "198.51.100."][salto * 3 / (SALTOS + 1)];
    let ponto = if salto == SALTOS { "23".to_owned() } else { acaso.preencher("1##") };
    let (perda, atraso) = (acaso.ate(4), salto * 9 + acaso.ate(12));
    let cor = if perda == 3 { VERMELHO } else { VERDE };
    (
        format!(
            " {salto:>2}. {:<17}{cor}{perda}.0%{VERDE} {atraso:>5}.{} ms\r\n",
            format!("{rede}{ponto}"),
            acaso.ate(10)
        ),
        90,
    )
}

/// Comandos digitados letra por letra, e a resposta de cada um.
fn comandos(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    const LETRAS: usize = 2;
    let do_comando = |c: &(&str, &[&str])| c.0.len().div_ceil(LETRAS) + c.1.len() + 2;
    let mut resta = passo % COMANDOS.iter().map(do_comando).sum::<usize>();
    for c in &COMANDOS {
        let (comando, resposta) = c;
        let digitando = comando.len().div_ceil(LETRAS);
        if resta == 0 {
            return (format!(" {VERMELHO}root@relay-07{VERDE}:~# {CLARO}"), 260);
        }
        if resta <= digitando {
            let trecho: String = comando.chars().skip((resta - 1) * LETRAS).take(LETRAS).collect();
            return (trecho, 28 + acaso.ate(40) as u32);
        }
        if resta == digitando + 1 {
            return (format!("{VERDE}\r\n"), 150);
        }
        if resta < do_comando(c) {
            return (format!(" {}\r\n", acaso.preencher(resposta[resta - digitando - 2])), 70);
        }
        resta -= do_comando(c);
    }
    (String::new(), 28)
}

fn copia(passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    const PARTES: usize = 12;
    let (qual, parte) = (passo / (PARTES + 2), passo % (PARTES + 2));
    if parte == 0 {
        return (format!("\r\n {CLARO}{}{VERDE}\r\n", acaso.preencher(ARQUIVOS[qual % ARQUIVOS.len()])), 60);
    }
    let feitas = parte - 1;
    let tamanho = largura.saturating_sub(24).clamp(5, 34);
    let cheias = tamanho * feitas / PARTES;
    let barra = format!("{}{APAGADO}{}{VERDE}", "█".repeat(cheias), "░".repeat(tamanho - cheias));
    let fim = if feitas == PARTES { "\r\n" } else { "" };
    let ritmo = acaso.preencher("##.# MB/s");
    (format!("\r {barra} {:3}%  {ritmo}{fim}", feitas * 100 / PARTES), 25 + acaso.ate(60) as u32)
}

/// A janela do meio, a única em português: quem está vendo precisa entender o susto.
fn principal(passo: usize, largura: usize) -> (String, u32) {
    let quanto = (passo * 100 / 58).min(100);
    let alvo = |nome| std::env::var(nome).unwrap_or_else(|_| "?".into()).chars().take(20).collect::<String>();
    let risco = "─".repeat(largura.saturating_sub(4).clamp(5, 60));
    let mut tela = format!(
        "\x1b[H\r\n  {VERMELHO}ACESSO REMOTO{VERDE}   sessão 0x7F3A\r\n  {APAGADO}{risco}{VERDE}\r\n  \
         Alvo     {CLARO}{:<20}{VERDE}\r\n  Usuário  {CLARO}{:<20}{VERDE}\r\n  \
         Origem   {CLARO}198.51.100.23{VERDE}\r\n\r\n",
        alvo("COMPUTERNAME"),
        alvo("USERNAME")
    );
    let mut antes = 0;
    for (etapa, pronta) in ETAPAS {
        let estado = if quanto >= pronta {
            format!("{CLARO}[ OK ]")
        } else if quanto >= antes {
            format!("{AMARELO}[ {}  ]", ['|', '/', '-', '\\'][passo % 4])
        } else {
            format!("{APAGADO}[    ]")
        };
        tela += &format!("  {estado}{} {etapa}{VERDE}\r\n", if quanto >= antes { VERDE } else { "" });
        antes = pronta;
    }
    let tamanho = largura.saturating_sub(10).clamp(5, 54);
    let cheias = tamanho * quanto / 100;
    tela += &format!(
        "\r\n  {}{APAGADO}{}{VERDE} {quanto:3}%\r\n\r\n",
        "█".repeat(cheias),
        "░".repeat(tamanho - cheias)
    );
    // Aceso o tempo todo: letra piscando é coisa de filme.
    tela += &if quanto == 100 {
        "  \x1b[97;41m   ACESSO CONCEDIDO   \x1b[0;92m".to_string()
    } else {
        format!("  {APAGADO}Não desligue o computador.{VERDE}")
    };
    (tela, 190)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Letras que aparecem, sem os comandos do terminal.
    fn visiveis(texto: &str) -> usize {
        let mut fora = false;
        let conta = |c: char| {
            let conta = !fora && c != '\x1b';
            fora = c == '\x1b' || (fora && !c.is_ascii_alphabetic());
            conta
        };
        texto.chars().filter(|c| !matches!(c, '\r' | '\n')).map(conta).filter(|c| *c).count()
    }

    #[test]
    fn todo_terminal_tem_o_que_mostrar_ate_o_fim() {
        for terminal in 0..QUANTOS {
            let (mut acaso, mut tempo, mut letras) = (Acaso(9), 0, 0);
            for passo in 0..3000 {
                let (texto, espera) = pedaco(terminal, passo, 58, &mut acaso);
                assert!((20..=700).contains(&espera), "{terminal}");
                (tempo, letras) = (tempo + espera, letras + visiveis(&texto));
            }
            assert!(tempo > 60_000 && letras > 3000, "{terminal}: {tempo} ms, {letras} letras");
        }
    }

    #[test]
    fn as_linhas_cabem_no_terminal() {
        for largura in [44, 58, 120] {
            for terminal in 0..QUANTOS {
                let mut acaso = Acaso(5);
                for passo in 0..600 {
                    let (texto, _) = pedaco(terminal, passo, largura, &mut acaso);
                    for linha in texto.split(['\r', '\n']) {
                        let letras = visiveis(linha);
                        // Com 44 letras, só as frases compridas passam para a linha de baixo.
                        assert!(letras <= largura.max(58), "{terminal}, {largura}: {letras} em {linha:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn o_codigo_sai_inteiro() {
        let tudo: String = (0..400).map(|p| codigo(p).0).collect();
        for linha in CODIGO {
            assert!(tudo.contains(&format!(" {linha}\r\n")), "{linha}");
        }
    }

    #[test]
    fn no_fim_todos_contam_que_era_brincadeira() {
        assert!(fim().starts_with(LIMPAR) && fim().contains("BRINCADEIRA"));
    }

    #[test]
    fn os_enderecos_sao_todos_de_exemplo() {
        let mut acaso = Acaso(3);
        for terminal in 0..QUANTOS {
            for passo in 0..600 {
                let (texto, _) = pedaco(terminal, passo, 58, &mut acaso);
                for palavra in texto.split(|c: char| !c.is_ascii_digit() && c != '.') {
                    let partes: Vec<_> = palavra.split('.').collect();
                    if partes.len() >= 4 && partes.iter().all(|p| !p.is_empty()) {
                        let rede = partes[..3].join(".");
                        assert!(["192.0.2", "198.51.100", "203.0.113"].contains(&rede.as_str()), "{palavra}");
                        assert!(partes[3].parse::<u32>().is_ok_and(|p| p < 256), "{palavra}");
                    }
                }
            }
        }
    }
}
