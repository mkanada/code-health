mod common;

use std::path::{Path, PathBuf};

use code_health::{
    collectors::jscpd,
    config::Config,
    mcp::{
        DUPLICATES_LITERAL_BUDGET_TOKENS, HEALTH_SUMMARY_BUDGET_TOKENS,
        params::{Common, DuplicatesLiteralParams, HealthSummaryParams},
    },
    root::Root,
};

fn ctx_mini() -> Option<(tempfile::TempDir, Root, Config, PathBuf)> {
    if code_health::runner::which("jscpd").is_none() {
        eprintln!("pulando: jscpd ausente");
        return None;
    }
    let (tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let config = Config::default();
    Some((tmp, root, config, caminho))
}

fn tem_par(rel: &jscpd::JscpdReport, a: &str, b: &str) -> bool {
    rel.clones.iter().any(|c| {
        (c.a.path.ends_with(a) && c.b.path.ends_with(b))
            || (c.a.path.ends_with(b) && c.b.path.ends_with(a))
    })
}

/// Critério 4: os dois pares plantados aparecem, sem par com `model.dart`.
#[test]
fn pares_plantados_aparecem_sem_model() {
    let Some((_tmp, root, config, caminho)) = ctx_mini() else {
        return;
    };
    let mut rel = jscpd::collect(&root, &caminho, &config, 50).expect("collect no mini");
    rel = jscpd::filtrar_excluidos(rel, &config.general.exclude);
    assert!(tem_par(&rel, "rust/src/a.rs", "rust/src/b.rs"), "{rel:?}");
    assert!(
        tem_par(&rel, "dart/lib/a.dart", "dart/lib/b.dart"),
        "{rel:?}"
    );
    assert!(
        !rel.clones
            .iter()
            .any(|c| c.a.path.contains("model.dart") || c.b.path.contains("model.dart")),
        "par com model.dart: {rel:?}"
    );
    // Caminhos relativos à raiz, com `/`.
    for c in &rel.clones {
        for f in [&c.a, &c.b] {
            assert!(!f.path.starts_with('/'), "absoluto: {}", f.path);
            assert!(!f.path.contains('\\'), "barra invertida: {}", f.path);
        }
    }
}

/// Critério 5: nada é criado no analisado fora de `.code-health/`.
#[test]
fn nada_fora_de_code_health() {
    let Some((_tmp, root, config, caminho)) = ctx_mini() else {
        return;
    };
    let antes_arquivos = lista_arquivos(&caminho);
    let antes_status = git_ignored(&caminho);
    let ctx = code_health::mcp::Ctx {
        root: root.clone(),
        config: config.clone(),
    };
    let texto = code_health::mcp::tool_duplicates_literal(
        &ctx,
        &DuplicatesLiteralParams {
            common: Common {
                path: None,
                top_n: None,
            },
            min_tokens: None,
            lang: None,
        },
    );
    assert!(!texto.is_error());
    // O cache mora em `.code-health/cache/`.
    assert!(
        caminho.join(".code-health").join("cache").is_dir(),
        "sem dir de cache"
    );
    let depois_arquivos = lista_arquivos(&caminho);
    assert_eq!(
        antes_arquivos, depois_arquivos,
        "arquivo criado fora de .code-health"
    );
    assert_eq!(
        antes_status,
        git_ignored(&caminho),
        "git status --porcelain --ignored mudou"
    );
}

/// A tool cabe no orçamento e o `health_summary` ganha a linha.
#[test]
fn texto_cabe_no_orcamento_e_health_tem_linha() {
    let Some((_tmp, root, config, _caminho)) = ctx_mini() else {
        return;
    };
    let ctx = code_health::mcp::Ctx { root, config };
    let texto = code_health::mcp::tool_duplicates_literal(
        &ctx,
        &DuplicatesLiteralParams {
            common: Common {
                path: None,
                top_n: None,
            },
            min_tokens: None,
            lang: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(DUPLICATES_LITERAL_BUDGET_TOKENS);
    assert!(corpo.contains("Duplicação literal:"), "{corpo}");
    assert!(
        code_health::budget::estimate_tokens(&corpo) <= DUPLICATES_LITERAL_BUDGET_TOKENS,
        "passou do orçamento"
    );
    // Filtro por formato funciona.
    let so_rust = code_health::mcp::tool_duplicates_literal(
        &ctx,
        &DuplicatesLiteralParams {
            common: Common {
                path: None,
                top_n: Some(5),
            },
            min_tokens: Some(50),
            lang: Some("rust".to_string()),
        },
    );
    let corpo_rust = so_rust.render(DUPLICATES_LITERAL_BUDGET_TOKENS);
    assert!(corpo_rust.contains("rust/src/"), "{corpo_rust}");

    let health = code_health::mcp::tool_health_summary(
        &ctx,
        &HealthSummaryParams {
            common: Common {
                path: None,
                top_n: None,
            },
        },
    );
    let corpo_health = health.render(HEALTH_SUMMARY_BUDGET_TOKENS);
    assert!(
        corpo_health.contains("Duplicação literal:"),
        "sem linha de duplicação: {corpo_health}"
    );
}

fn lista_arquivos(raiz: &Path) -> Vec<String> {
    let mut saida = Vec::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(atual) = pilha.pop() {
        let Ok(itens) = std::fs::read_dir(&atual) else {
            continue;
        };
        for item in itens.flatten() {
            let caminho = item.path();
            let rel = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .display()
                .to_string()
                .replace('\\', "/");
            if rel.starts_with(".code-health") || rel.starts_with(".git/") || rel == ".git" {
                continue;
            }
            if caminho.is_dir() {
                pilha.push(caminho);
            } else {
                saida.push(rel);
            }
        }
    }
    saida.sort();
    saida
}

fn git_ignored(raiz: &Path) -> String {
    let saida = std::process::Command::new("git")
        .current_dir(raiz)
        .args(["status", "--porcelain", "--ignored"])
        .output()
        .expect("git status");
    assert!(saida.status.success());
    // `.code-health/` é a área de escrita permitida (P02): ignora suas
    // linhas para comparar só o resto do repositório.
    String::from_utf8_lossy(&saida.stdout)
        .lines()
        .filter(|l| !l.contains(".code-health"))
        .collect::<Vec<_>>()
        .join("\n")
}
