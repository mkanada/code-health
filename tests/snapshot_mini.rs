mod common;

use code_health::{
    budget,
    config::Config,
    mcp::{
        SNAPSHOT_BUDGET_TOKENS, TREND_BUDGET_TOKENS,
        params::{Common, HealthSummaryParams, SnapshotParams, TrendParams},
    },
    root::Root,
};

fn ctx_mini() -> (tempfile::TempDir, code_health::mcp::Ctx) {
    let (tmp, caminho) = common::copy_mini();
    let ctx = code_health::mcp::Ctx {
        root: Root::new(&caminho),
        config: Config::default(),
    };
    (tmp, ctx)
}

fn snapshot(ctx: &code_health::mcp::Ctx, label: Option<&str>) -> String {
    let texto = code_health::mcp::tool_snapshot(
        ctx,
        &SnapshotParams {
            label: label.map(|s| s.to_string()),
            refresh: None,
        },
    );
    assert!(!texto.is_error(), "snapshot errou");
    let corpo = texto.render(SNAPSHOT_BUDGET_TOKENS);
    assert!(
        budget::estimate_tokens(&corpo) <= SNAPSHOT_BUDGET_TOKENS,
        "snapshot passou do teto: {corpo}"
    );
    corpo
}

fn trend(ctx: &code_health::mcp::Ctx, metric: &str, scope_name: Option<&str>) -> String {
    let texto = code_health::mcp::tool_trend(
        ctx,
        &TrendParams {
            metric: metric.to_string(),
            scope: None,
            scope_name: scope_name.map(|s| s.to_string()),
            last_n: None,
        },
    );
    assert!(!texto.is_error(), "trend errou");
    let corpo = texto.render(TREND_BUDGET_TOKENS);
    assert!(
        budget::estimate_tokens(&corpo) <= TREND_BUDGET_TOKENS,
        "trend passou do teto: {corpo}"
    );
    corpo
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

/// Critério 3: snapshot no commit 1, +50 linhas de Rust, snapshot no commit 2
/// → `trend` mostra os dois com a variação certa e o `health_summary` mostra
/// `+`. Um terceiro `snapshot` sem mudança devolve `nada mudou`.
#[test]
fn snapshot_trend_e_variacao_no_mini() {
    let (_tmp, ctx) = ctx_mini();
    let raiz = ctx.root.path().to_path_buf();

    // Sem snapshot: o health avisa que não há histórico.
    let texto = code_health::mcp::tool_health_summary(
        &ctx,
        &HealthSummaryParams {
            common: Common {
                path: None,
                top_n: None,
            },
        },
    );
    assert!(
        texto
            .render(code_health::mcp::HEALTH_SUMMARY_BUDGET_TOKENS)
            .contains("Sem snapshot anterior"),
    );

    let corpo1 = snapshot(&ctx, None);
    assert!(corpo1.contains("snapshot #1 gravado"), "{corpo1}");

    // +50 linhas de Rust válidas e commit 2.
    let alvo = raiz.join("rust/src/a.rs");
    let mut extra = String::new();
    for i in 0..25 {
        extra.push_str(&format!("#[allow(dead_code)]\nfn extra_p08_{i}() {{}}\n"));
    }
    let antes = std::fs::read_to_string(&alvo).unwrap();
    std::fs::write(&alvo, format!("{antes}\n{extra}")).unwrap();
    git(&raiz, &["add", "."]);
    git(&raiz, &["commit", "-qm", "mais 50 linhas"]);

    let corpo2 = snapshot(&ctx, Some("depois das 50 linhas"));
    assert!(corpo2.contains("snapshot #2 gravado"), "{corpo2}");
    assert!(corpo2.contains("depois das 50 linhas"), "{corpo2}");

    let serie = trend(&ctx, "code", None);
    assert!(serie.contains("#1"), "{serie}");
    assert!(serie.contains("#2"), "{serie}");
    assert!(serie.contains("total: +"), "{serie}");

    let texto = code_health::mcp::tool_health_summary(
        &ctx,
        &HealthSummaryParams {
            common: Common {
                path: None,
                top_n: None,
            },
        },
    );
    let corpo = texto.render(code_health::mcp::HEALTH_SUMMARY_BUDGET_TOKENS);
    assert!(corpo.contains("desde #1"), "{corpo}");
    assert!(!corpo.contains("Sem snapshot anterior"), "{corpo}");

    // Sem mudança: não grava.
    let corpo3 = snapshot(&ctx, None);
    assert!(
        corpo3.contains("nada mudou desde o snapshot #2"),
        "{corpo3}"
    );

    // Rótulo novo grava mesmo sem mudança; repetir o rótulo não.
    let corpo4 = snapshot(&ctx, Some("marco"));
    assert!(corpo4.contains("snapshot #3 gravado"), "{corpo4}");
    let corpo5 = snapshot(&ctx, Some("marco"));
    assert!(
        corpo5.contains("nada mudou desde o snapshot #3"),
        "{corpo5}"
    );
}

/// `trend` com métrica desconhecida lista as chaves; escopo exige nome.
#[test]
fn trend_desconhecida_e_escopo() {
    let (_tmp, ctx) = ctx_mini();
    let corpo1 = snapshot(&ctx, None);
    assert!(corpo1.contains("gravado"), "{corpo1}");

    let texto = code_health::mcp::tool_trend(
        &ctx,
        &TrendParams {
            metric: "metrica_que_nao_existe".to_string(),
            scope: None,
            scope_name: None,
            last_n: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(TREND_BUDGET_TOKENS);
    assert!(corpo.contains("métrica desconhecida"), "{corpo}");
    assert!(corpo.contains("code"), "{corpo}");

    let texto = code_health::mcp::tool_trend(
        &ctx,
        &TrendParams {
            metric: "code".to_string(),
            scope: Some("file".to_string()),
            scope_name: None,
            last_n: None,
        },
    );
    assert!(texto.is_error());
    assert!(
        texto
            .render(TREND_BUDGET_TOKENS)
            .contains("informe scope_name"),
    );

    // Com nome: série por arquivo funciona (só `code` e `complexity`).
    let corpo = trend(&ctx, "code", None);
    assert!(corpo.contains("#1"), "{corpo}");
    let texto = code_health::mcp::tool_trend(
        &ctx,
        &TrendParams {
            metric: "code".to_string(),
            scope: Some("file".to_string()),
            scope_name: Some("rust/src/a.rs".to_string()),
            last_n: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(TREND_BUDGET_TOKENS);
    assert!(corpo.contains("#1"), "{corpo}");
}
