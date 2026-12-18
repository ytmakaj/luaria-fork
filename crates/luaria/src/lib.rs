pub mod arquivos;
pub mod clientes;
pub mod conexao;
pub mod eh_frame;
pub mod estado_jogo;
pub mod sonda;
pub mod engine;
pub mod nativas;
pub mod elf;
pub mod hook;
pub mod luau;
pub mod opcodes;
pub mod plt;
pub mod ponte;
pub mod ponte_codec;
pub mod ponte_layout;
pub mod ponte_nativas;
pub mod prelude;
pub mod process;
pub mod remote;
pub mod remoto;
pub mod scan;
pub mod vm;
pub mod xref;

pub use elf::Elf;
pub use vm::Anchors;

/// Descobre o payload ativo do Mocktail, seja instalado via AppImage ou Flatpak.
pub fn payload_ativo() -> Option<std::path::PathBuf> {
    let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
    let bases = [
        home.join(".local/share/mocktail"),
        home.join(".var/app/space.bigrat.mocktail/data/mocktail"),
    ];

    for base in bases {
        let txt = match std::fs::read_to_string(base.join("current.json")) {
            Ok(txt) => txt,
            Err(_) => continue,
        };
        let j: serde_json::Value = match serde_json::from_str(&txt) {
            Ok(j) => j,
            Err(_) => continue,
        };
        let rel = match j.get("payload_path").and_then(serde_json::Value::as_str) {
            Some(rel) => std::path::Path::new(rel),
            None => continue,
        };

        // current.json must point inside Mocktail's own data directory.
        if rel.is_absolute()
            || rel.components().any(|c| matches!(c, std::path::Component::ParentDir))
        {
            continue;
        }

        let so = base.join(rel).join("libroblox.so");
        if so.is_file() {
            return Some(so);
        }
    }

    None
}
