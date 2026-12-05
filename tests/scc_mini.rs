mod common;

use std::path::Path;

use code_health::{
    collectors::scc,
    config::Config,
    mcp::{
        HEALTH_SUMMARY_BUDGET_TOKENS, LARGEST_UNITS_BUDGET_TOKENS,
        params::{Common, HealthSummaryParams, LargestUnitsParams},
    },
    root::Root,
};

fn tem_scc() -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths)
        .map(|d| d.join("scc"))
        .any(|c| c.is_file())
}

fn ctx_mini() -> Option<(tempfile::TempDir, Root, Config, std::path::PathBuf)> {
    if !tem_scc() {
        eprintln!("pulando: scc ausente");
        return None;
    }
    let (tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let config = Config::default();
    Some((tmp, root, config, caminho))
}

#[test]
fn big_e_primeiro_em_complexidade_entre_rs() {
    let Some((_tmp, root, config, caminho)) = ctx_mini() else {
        return;
    };
    let rel = scc::collect(&root, &caminho, &config).expect("collect no mini");
    // Caminhos relativos à raiz, com `/` (nunca absoluto, nunca `\`).
    assert!(!rel.files.is_empty());
    for f in &rel.files {
        assert!(!f.path.starts_with('/'), "absoluto: {}", f.path);
        assert!(!f.path.contains('\\'), "barra invertida: {}", f.path);
        assert!(
            Path::new(&caminho.join(&f.path)).exists() || f.path.contains('/'),
            "fora da raiz: {}",
            f.path
        );
    }
    // `big.rs` primeiro em complexidade entre os `.rs`.
    let mut rs: Vec<_> = rel
        .files
        .iter()
        .filter(|f| f.path.ends_with(".rs"))
        .collect();
    assert!(rs.len() >= 4, "poucos .rs: {}", rs.len());
    rs.sort_by(|a, b| {
        b.complexity
            .cmp(&a.complexity)
            .then(b.code.cmp(&a.code))
            .then(a.path.cmp(&b.path))
    });
    assert!(
        rs[0].path.ends_with("rust/src/big.rs"),
        "primeiro foi {}",
        rs[0].path
    );
    // Pacotes do mini.
    assert_eq!(
        scc::package_of(&root, "rust/src/a.rs").as_deref(),
        Some("mini")
    );
    assert_eq!(
        scc::package_of(&root, "dart/lib/a.dart").as_deref(),
        Some("mini")
    );
}

#[test]
fn health_summary_no_mini_cabe_no_orcamento() {
    let Some((_tmp, root, config, _caminho)) = ctx_mini() else {
        return;
    };
    let ctx = code_health::mcp::Ctx { root, config };
    let texto = code_health::mcp::tool_health_summary(
        &ctx,
        &HealthSummaryParams {
            common: Common {
                path: None,
                top_n: None,
            },
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(HEALTH_SUMMARY_BUDGET_TOKENS);
    assert!(corpo.contains("Totais por linguagem"), "{corpo}");
    assert!(corpo.contains("Maiores arquivos"), "{corpo}");
    assert!(
        code_health::budget::estimate_tokens(&corpo) <= HEALTH_SUMMARY_BUDGET_TOKENS,
        "passou do orçamento"
    );
}

#[test]
fn largest_units_no_mini_cabe_no_orcamento() {
    let Some((_tmp, root, config, _caminho)) = ctx_mini() else {
        return;
    };
    let ctx = code_health::mcp::Ctx { root, config };
    let texto = code_health::mcp::tool_largest_units(
        &ctx,
        &LargestUnitsParams {
            common: Common {
                path: None,
                top_n: None,
            },
            kind: Some("file".to_string()),
            lang: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(LARGEST_UNITS_BUDGET_TOKENS);
    assert!(
        code_health::budget::estimate_tokens(&corpo) <= LARGEST_UNITS_BUDGET_TOKENS,
        "passou do orçamento"
    );
    // Filtro por linguagem funciona.
    let so_dart = code_health::mcp::tool_largest_units(
        &ctx,
        &LargestUnitsParams {
            common: Common {
                path: None,
                top_n: Some(3),
            },
            kind: None,
            lang: Some("dart".to_string()),
        },
    );
    let corpo_dart = so_dart.render(LARGEST_UNITS_BUDGET_TOKENS);
    assert!(corpo_dart.contains("dart/lib/"), "{corpo_dart}");
}
