mod common;

use code_health::{
    budget,
    config::Config,
    mcp::{
        DEAD_CODE_BUDGET_TOKENS, LINT_SUMMARY_BUDGET_TOKENS,
        params::{Common, DeadCodeParams, LintSummaryParams},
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

fn comum() -> Common {
    Common {
        path: None,
        top_n: None,
    }
}

/// Critério 3: `dead_code` lista `dart/lib/unused.dart` (com DCL) ou o
/// aviso de indisponível (sem DCL); `rust/src/orphan.rs` e a dependência
/// sem uso quando o shear está presente; tudo dentro do teto.
#[test]
fn dead_code_no_mini() {
    if code_health::runner::which("dart").is_none() {
        eprintln!("pulando: dart ausente");
        return;
    }
    let (_tmp, ctx) = ctx_mini();
    let texto = code_health::mcp::tool_dead_code(
        &ctx,
        &DeadCodeParams {
            common: comum(),
            refresh: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(DEAD_CODE_BUDGET_TOKENS);
    assert!(
        budget::estimate_tokens(&corpo) <= DEAD_CODE_BUDGET_TOKENS,
        "passou do teto"
    );
    // Rust (shear): ou lista ou avisa que está sem a ferramenta.
    assert!(
        corpo.contains("rust/src/orphan.rs") || corpo.contains("cargo-shear não disponível"),
        "{corpo}"
    );
    // Dart (DCL): ou lista o `unused.dart` ou avisa que está sem a ferramenta.
    assert!(
        corpo.contains("dart/lib/unused.dart")
            || corpo.contains("dart_code_linter não está no projeto")
            || corpo.contains("dart não disponível"),
        "{corpo}"
    );
    // Sem `pub get` no mini: o analisador avisa que está incompleto.
    assert!(corpo.contains("sem pub get"), "{corpo}");
}

/// Critério 3: `lint_summary` cabe no teto e traz as seções.
#[test]
fn lint_summary_no_mini_cabe_no_teto() {
    if code_health::runner::which("dart").is_none() {
        eprintln!("pulando: dart ausente");
        return;
    }
    let (_tmp, ctx) = ctx_mini();
    let texto = code_health::mcp::tool_lint_summary(
        &ctx,
        &LintSummaryParams {
            common: comum(),
            refresh: None,
            tool: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(LINT_SUMMARY_BUDGET_TOKENS);
    assert!(
        budget::estimate_tokens(&corpo) <= LINT_SUMMARY_BUDGET_TOKENS,
        "passou do teto"
    );
    assert!(corpo.contains("Lints —"), "{corpo}");
    assert!(corpo.contains("Por regra:"), "{corpo}");
    assert!(corpo.contains("Arquivos com mais ocorrências:"), "{corpo}");
    // O mini tem o `too_many_lines` do clippy (se o cargo estiver presente).
    if code_health::runner::which("cargo").is_some() {
        assert!(corpo.contains("clippy::too_many_lines"), "{corpo}");
    }
}

/// `health_summary` ganha as duas linhas lentas e, com DCL, as funções.
#[test]
fn health_summary_no_mini_tem_linhas_lentas() {
    if code_health::runner::which("dart").is_none() {
        eprintln!("pulando: dart ausente");
        return;
    }
    let (_tmp, ctx) = ctx_mini();
    let texto = code_health::mcp::tool_health_summary(
        &ctx,
        &code_health::mcp::params::HealthSummaryParams { common: comum() },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(code_health::mcp::HEALTH_SUMMARY_BUDGET_TOKENS);
    assert!(corpo.contains("Sem uso:"), "{corpo}");
    assert!(corpo.contains("Lints:"), "{corpo}");
    // Com DCL, as funções mais complexas aparecem; sem ele, o aviso.
    assert!(
        corpo.contains("Funções Dart mais complexas:")
            || corpo.contains("dart_code_linter não está no projeto")
            || corpo.contains("dart não disponível"),
        "{corpo}"
    );
}

/// Critério 4: com o DCL inacessível (simulado), `dead_code` continua
/// listando o que vem do Rust e mostra o aviso do DCL.
#[test]
fn dead_code_sem_dcl_mostra_aviso_e_mantem_rust() {
    if code_health::runner::which("dart").is_none()
        || code_health::runner::which("cargo-shear").is_none()
    {
        eprintln!("pulando: dart ou cargo-shear ausente");
        return;
    }
    let (_tmp, ctx) = ctx_mini();
    let texto = code_health::mcp::tool_dead_code_completo(
        &ctx,
        &DeadCodeParams {
            common: comum(),
            refresh: None,
        },
        "cargo",
        "cargo-shear",
        "dart",
        "code-health-programa-que-nao-existe-xyz",
        Some(code_health::collectors::dart_linter::DclComo::Global),
    );
    assert!(!texto.is_error());
    let corpo = texto.render(DEAD_CODE_BUDGET_TOKENS);
    assert!(corpo.contains("rust/src/orphan.rs"), "{corpo}");
    assert!(corpo.contains("não instalado"), "{corpo}");
}
