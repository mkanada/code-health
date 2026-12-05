mod common;

use code_health::{
    budget,
    config::Config,
    mcp::{
        HOTSPOTS_BUDGET_TOKENS,
        params::{Common, HotspotsParams},
    },
    root::Root,
};

fn ctx_mini() -> Option<(tempfile::TempDir, code_health::mcp::Ctx)> {
    let paths = std::env::var_os("PATH")?;
    for prog in ["scc", "git"] {
        if !std::env::split_paths(&paths)
            .map(|d| d.join(prog))
            .any(|c| c.is_file())
        {
            eprintln!("pulando: {prog} ausente");
            return None;
        }
    }
    let (tmp, caminho) = common::copy_mini();
    let ctx = code_health::mcp::Ctx {
        root: Root::new(&caminho),
        config: Config::default(),
    };
    Some((tmp, ctx))
}

fn git(caminho: &std::path::Path, args: &[&str]) {
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(caminho)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Teste")
        .env("GIT_AUTHOR_EMAIL", "teste@example.com")
        .env("GIT_COMMITTER_NAME", "Teste")
        .env("GIT_COMMITTER_EMAIL", "teste@example.com");
    let saida = cmd.output().expect("spawn git");
    assert!(
        saida.status.success(),
        "git {args:?} falhou: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
}

fn hotspots(ctx: &code_health::mcp::Ctx, since: Option<&str>, lang: Option<&str>) -> String {
    let texto = code_health::mcp::tool_hotspots(
        ctx,
        &HotspotsParams {
            common: Common {
                path: None,
                top_n: None,
            },
            since: since.map(|s| s.to_string()),
            lang: lang.map(|l| l.to_string()),
        },
    );
    assert!(!texto.is_error(), "hotspots errou");
    let corpo = texto.render(HOTSPOTS_BUDGET_TOKENS);
    assert!(
        budget::estimate_tokens(&corpo) <= HOTSPOTS_BUDGET_TOKENS,
        "hotspots passou do teto: {corpo}"
    );
    corpo
}

/// Critério 3: três commits mexem em `rust/src/big.rs` e um em
/// `rust/src/a.rs` → `big.rs` é o primeiro hotspot de Rust; `a.rs` não
/// aparece (`commits < 2`).
#[test]
fn big_rs_e_hotspot_e_a_rs_nao() {
    let Some((_tmp, ctx)) = ctx_mini() else {
        return;
    };
    let raiz = ctx.root.path().to_path_buf();

    for i in 0..3 {
        let alvo = raiz.join("rust/src/big.rs");
        let antes = std::fs::read_to_string(&alvo).unwrap();
        std::fs::write(&alvo, format!("{antes}\n// churn {i}\n")).unwrap();
        git(&raiz, &["add", "."]);
        git(&raiz, &["commit", "-qm", &format!("mexe em big {i}")]);
    }
    let alvo = raiz.join("rust/src/a.rs");
    let antes = std::fs::read_to_string(&alvo).unwrap();
    std::fs::write(&alvo, format!("{antes}\n// churn unico\n")).unwrap();
    git(&raiz, &["add", "."]);
    git(&raiz, &["commit", "-qm", "mexe em a uma vez"]);

    let corpo = hotspots(&ctx, None, Some("rust"));
    assert!(corpo.contains("Hotspots"), "{corpo}");
    assert!(corpo.contains("rust/src/big.rs"), "{corpo}");
    assert!(corpo.contains("3 commits"), "{corpo}");
    assert!(!corpo.contains("rust/src/a.rs"), "{corpo}");

    // Sem filtro de linguagem: seção Rust existe e `big.rs` continua nela.
    let corpo = hotspots(&ctx, None, None);
    assert!(corpo.contains("Rust:"), "{corpo}");
    let secao_rust = corpo.split("Rust:").nth(1).unwrap_or("");
    assert!(secao_rust.contains("rust/src/big.rs"), "{corpo}");

    // `largest_units` mostra a coluna churn (3 commits no big.rs).
    let texto = code_health::mcp::tool_largest_units(
        &ctx,
        &code_health::mcp::params::LargestUnitsParams {
            common: Common {
                path: None,
                top_n: None,
            },
            kind: Some("file".to_string()),
            lang: Some("rust".to_string()),
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(code_health::mcp::LARGEST_UNITS_BUDGET_TOKENS);
    let linha_big = corpo
        .lines()
        .find(|l| l.contains("rust/src/big.rs"))
        .expect("big.rs no largest_units");
    assert!(linha_big.ends_with("  3"), "{linha_big}");
}

/// `since` inválido é erro de tool com a lista de formatos.
#[test]
fn since_invalido_e_erro() {
    let Some((_tmp, ctx)) = ctx_mini() else {
        return;
    };
    let texto = code_health::mcp::tool_hotspots(
        &ctx,
        &HotspotsParams {
            common: Common {
                path: None,
                top_n: None,
            },
            since: Some("ontem".to_string()),
            lang: None,
        },
    );
    assert!(texto.is_error());
    let corpo = texto.render(HOTSPOTS_BUDGET_TOKENS);
    assert!(corpo.contains("90d"), "{corpo}");
}

/// O snapshot grava `churn_commits` por arquivo e `hotspot_top` no repo.
#[test]
fn snapshot_grava_churn_e_hotspot_top() {
    let Some((_tmp, ctx)) = ctx_mini() else {
        return;
    };
    let raiz = ctx.root.path().to_path_buf();
    let alvo = raiz.join("rust/src/big.rs");
    let antes = std::fs::read_to_string(&alvo).unwrap();
    for i in 0..2 {
        std::fs::write(&alvo, format!("{antes}\n// churn snap {i}\n")).unwrap();
        git(&raiz, &["add", "."]);
        git(&raiz, &["commit", "-qm", &format!("snap {i}")]);
    }
    let texto = code_health::mcp::tool_snapshot(
        &ctx,
        &code_health::mcp::params::SnapshotParams {
            label: None,
            refresh: None,
        },
    );
    assert!(!texto.is_error(), "snapshot errou");
    let loja = code_health::store::Store::open(&ctx.root).unwrap();
    let chaves_repo = loja.chaves(Some("repo")).unwrap();
    assert!(
        chaves_repo.contains(&"hotspot_top".to_string()),
        "{chaves_repo:?}"
    );
    let chaves_file = loja.chaves(Some("file")).unwrap();
    assert!(
        chaves_file.contains(&"churn_commits".to_string()),
        "{chaves_file:?}"
    );
    let serie = loja
        .serie("churn_commits", "file", "rust/src/big.rs", 10)
        .unwrap();
    assert_eq!(serie.len(), 1);
    assert_eq!(serie[0].valor, 2.0);
}
