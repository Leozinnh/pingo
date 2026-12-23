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
];

fn main() {
    let permissoes = tauri_build::AppManifest::new().commands(COMANDOS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(permissoes))
        .expect("erro ao preparar o programa");
}
