/// O que as páginas podem pedir ao programa. Um comando fora daqui é recusado.
const COMANDOS: &[&str] = &[
    "ler_listas",
    "salvar",
    "apagar",
    "restaurar",
    "abrir_link",
    "comemorar",
    "atalho",
    "ligar_atalho",
    "pomodoro",
    "pomodoro_pedir",
    "ouvido_frase",
    "ouvido_feito",
    "conversa",
    "conversa_ligar",
    "conversa_guardar",
    "conversa_apagar",
    "conversa_testar",
    "copiados",
    "copiados_ligar",
    "copiados_usar",
    "copiados_esquecer",
    "sites",
    "sites_juntar",
    "sites_tirar",
    "sites_conferir",
    "sites_fora",
    "espaco_discos",
    "espaco",
    "espaco_medir",
    "espaco_parar",
    "espaco_abrir",
    "epoca",
    "epoca_vestir",
    "epoca_aniversario",
    "dev",
    "dev_comando",
    "dev_ajustar",
    "dev_pasta_juntar",
    "dev_pasta_tirar",
    "dev_github",
    "dev_abrir",
    "visita_entrar",
    "visita_convite",
    "visita_aceitar",
    "visita_mandar",
    "visita_tirar",
    "visita_sair",
];

fn main() {
    // O número da versão mora lá. Sem isto, mudar só ele deixaria o programa com o número antigo, e o
    // Pingo ofereceria a mesma atualização para sempre.
    println!("cargo:rerun-if-changed=../package.json");
    let permissoes = tauri_build::AppManifest::new().commands(COMANDOS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(permissoes))
        .expect("erro ao preparar o programa");
}
