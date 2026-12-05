mod common;

use std::process::Command;

#[test]
fn mini_copia_com_git_e_compila() {
    let (_tmp, caminho) = common::copy_mini();
    assert!(caminho.join("rust/src/a.rs").exists());
    assert!(caminho.join("dart/lib/a.dart").exists());
    // `cargo check` no fixture, sem sujar o fixture (TARGET_DIR temporário).
    let manifest = caminho.join("rust/Cargo.toml");
    let alvo = std::env::temp_dir().join(format!("ch-mini-check-{}", std::process::id()));
    let saida = Command::new("cargo")
        .arg("check")
        .arg("--manifest-path")
        .arg(&manifest)
        .env("CARGO_TARGET_DIR", &alvo)
        .output()
        .expect("spawn cargo check");
    assert!(
        saida.status.success(),
        "cargo check falhou: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
}

#[test]
fn mini_tem_git_init() {
    let (_tmp, caminho) = common::copy_mini();
    assert!(caminho.join(".git").exists());
}
