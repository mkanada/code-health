mod common;

use code_health::{collectors::rust_ws, config::Config, root::Root};

/// Workspaces sob o mini: só `rust/` (crate solto, sem `[workspace]`).
#[test]
fn acha_o_crate_rust() {
    let (_tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let bases = rust_ws::rust_workspaces(&root, &caminho, &Config::default().general.exclude);
    assert_eq!(bases, vec![caminho.join("rust")]);
}

/// Critério 4 (clippy): `too_many_lines` aponta `rust/src/big.rs`.
/// Pula sem `cargo`.
#[test]
fn clippy_aponta_big_rs() {
    if code_health::runner::which("cargo").is_none() {
        eprintln!("pulando: cargo ausente");
        return;
    }
    let (_tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let config = Config::default();
    let ws = caminho.join("rust");
    let saida =
        code_health::collectors::clippy::collect(&root, &ws, &config).expect("clippy no mini");
    assert!(
        saida
            .report
            .hits
            .iter()
            .any(|h| h.rule == "clippy::too_many_lines" && h.path == "rust/src/big.rs"),
        "sem too_many_lines em big.rs: {:?}",
        saida.report.hits
    );
}

/// Critério 4 (shear): dependência sem uso plantada + `rust/src/orphan.rs`.
/// Pula sem `cargo-shear`.
#[test]
fn shear_aponta_itoa_e_orphan() {
    if code_health::runner::which("cargo-shear").is_none() {
        eprintln!("pulando: cargo-shear ausente");
        return;
    }
    let (_tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let config = Config::default();
    let ws = caminho.join("rust");
    let rel = code_health::collectors::shear::collect(&root, &ws, &config).expect("shear no mini");
    use code_health::collectors::shear::DeadItem;
    assert!(
        rel.items.iter().any(|i| matches!(
            i,
            DeadItem::UnusedDependency { manifest, name }
            if manifest == "rust/Cargo.toml" && name == "itoa"
        )),
        "sem itoa sem uso: {:?}",
        rel.items
    );
    assert!(
        rel.items.iter().any(|i| matches!(
            i,
            DeadItem::OrphanFile { path } if path == "rust/src/orphan.rs"
        )),
        "sem orphan.rs: {:?}",
        rel.items
    );
}

/// Critério 5: o fixture original não ganha `target/` nem `Cargo.lock`
/// (os testes rodam na cópia temporária; a cópia tem `.code-health/target`).
#[test]
fn fixture_original_sem_target_nem_lock() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/rust");
    assert!(
        !raiz.join("target").exists(),
        "target/ criado no fixture: {}",
        raiz.display()
    );
    assert!(
        !raiz.join("Cargo.lock").exists(),
        "Cargo.lock criado no fixture: {}",
        raiz.display()
    );
}
