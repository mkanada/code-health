mod common;

use code_health::{
    config::Config,
    mcp::{LARGEST_UNITS_BUDGET_TOKENS, params::LargestUnitsParams},
    root::Root,
    store::Store,
    units,
};

fn ctx_mini() -> Option<(tempfile::TempDir, Root, Config, Store)> {
    let (tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let mut cfg = Config::default();
    // Mínimos baixos para o mini: até o `copyWith` (pequeno) ser extraído e
    // poder ser marcado `excluded` (critério 4).
    cfg.semantic.min_nodes_function = 1;
    cfg.semantic.min_nodes_block = 1;
    let loja = Store::open(&root).unwrap();
    Some((tmp, root, cfg, loja))
}

/// Critério 4: nomes, assinaturas, linhas, maior função, `excluded` e hash.
#[test]
fn mini_unidades_basicas() {
    let Some((_tmp, root, cfg, mut loja)) = ctx_mini() else {
        return;
    };
    let stats = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert!(stats.files_parsed > 0, "{stats:?}");
    assert_eq!(stats.files_with_errors, 0, "{stats:?}");
    let funcoes = loja.funcoes().unwrap();
    assert!(!funcoes.is_empty());

    // `parse_pairs` (Rust): nome, assinatura e linhas certas.
    let parse_pairs = funcoes
        .iter()
        .find(|f| f.path == "rust/src/a.rs" && f.name.as_deref() == Some("parse_pairs"))
        .expect("parse_pairs");
    assert_eq!(parse_pairs.kind, "function");
    assert_eq!(parse_pairs.start_line, 2);
    assert_eq!(parse_pairs.end_line, 30);
    assert_eq!(
        parse_pairs.signature.as_deref(),
        Some("pub fn parse_pairs(texto: &str) -> Vec<(String, String)>")
    );
    assert!(!parse_pairs.excluded);
    assert!(!parse_pairs.is_test);
    // Comentários fora do `normalized` (o corpo não cita a normalização).
    assert!(
        !parse_pairs.normalized.contains("Normaliza"),
        "{}",
        parse_pairs.normalized
    );
    assert!(parse_pairs.normalized.contains("strip_prefix"));

    // `parseLines` (Dart): nome, assinatura e linhas certas.
    let parse_lines = funcoes
        .iter()
        .find(|f| f.path == "dart/lib/a.dart" && f.name.as_deref() == Some("parseLines"))
        .expect("parseLines");
    assert_eq!(parse_lines.kind, "function");
    assert_eq!(parse_lines.start_line, 2);
    assert_eq!(parse_lines.end_line, 27);
    assert_eq!(
        parse_lines.signature.as_deref(),
        Some("Map<String, String> parseLines(String texto)")
    );

    // `big.rs` tem a maior função (loc e ast_nodes dominam o mini).
    let maior = funcoes.iter().max_by_key(|f| f.loc).unwrap();
    assert_eq!(maior.path, "rust/src/big.rs");
    assert_eq!(maior.name.as_deref(), Some("classifica"));

    // `copyWith` sai marcado `excluded` (está em `semantic.excluded_names`).
    let copy_with = funcoes
        .iter()
        .find(|f| f.name.as_deref() == Some("Modelo.copyWith"))
        .expect("copyWith");
    assert!(copy_with.excluded, "{copy_with:?}");
    assert!(!copy_with.is_test);
}

/// Critério 4 (fim): duas funções que só diferem em comentários e espaços
/// têm o mesmo hash.
#[test]
fn hash_ignora_comentario_e_espaco() {
    let tmp = tempfile::tempdir().unwrap();
    let root = Root::new(tmp.path());
    std::fs::create_dir_all(tmp.path().join("rust/src")).unwrap();
    let f1 = "/// Soma dois números.\nfn soma(a: i32, b: i32) -> i32 {\n    // detalhe interno\n    a + b\n}\n";
    let f2 = "fn soma( a:i32,b:i32, ) -> i32{a+b}";
    std::fs::write(tmp.path().join("rust/src/uma.rs"), f1).unwrap();
    std::fs::write(tmp.path().join("rust/src/outra.rs"), f2).unwrap();
    let mut cfg = Config::default();
    cfg.semantic.min_nodes_function = 1;
    let mut loja = Store::open(&root).unwrap();
    let stats = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert_eq!(stats.files_with_errors, 0);
    let funcoes = loja.funcoes().unwrap();
    assert_eq!(funcoes.len(), 2, "{funcoes:?}");
    assert_eq!(funcoes[0].hash, funcoes[1].hash);
    // E o comentário não vazou para nenhum dos dois.
    for f in &funcoes {
        assert!(!f.normalized.contains("detalhe"), "{}", f.normalized);
    }
}

/// Critério 5: segunda chamada não parseia nada; editar parseia 1; apagar
/// remove as unidades.
#[test]
fn incremental_parseia_so_o_que_mudou() {
    let tmp = tempfile::tempdir().unwrap();
    let root = Root::new(tmp.path());
    std::fs::create_dir_all(tmp.path().join("rust/src")).unwrap();
    let caminho = tmp.path().join("rust/src/lib.rs");
    std::fs::write(&caminho, "fn a() -> i32 {\n  1\n}\n").unwrap();
    let mut cfg = Config::default();
    cfg.semantic.min_nodes_function = 1;
    let mut loja = Store::open(&root).unwrap();

    let s1 = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert_eq!(s1.files_parsed, 1);
    assert_eq!(loja.funcoes().unwrap().len(), 1);

    let s2 = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert_eq!(s2.files_parsed, 0, "{s2:?}");
    assert_eq!(s2.files_seen, 1);
    assert_eq!(loja.funcoes().unwrap().len(), 1);

    std::fs::write(&caminho, "fn a() -> i32 {\n  2\n}\n").unwrap();
    let s3 = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert_eq!(s3.files_parsed, 1, "{s3:?}");
    assert_eq!(loja.funcoes().unwrap().len(), 1);

    std::fs::remove_file(&caminho).unwrap();
    let s4 = units::refresh_units(&root, &cfg, &mut loja).unwrap();
    assert_eq!(s4.files_parsed, 0, "{s4:?}");
    assert!(loja.funcoes().unwrap().is_empty());
}

/// Snapshot grava `fn_max_lines` e `fns_over_limit` por `repo` e `lang`.
#[test]
fn snapshot_grava_fn_max_lines() {
    let Some((_tmp, root, cfg, _loja)) = ctx_mini() else {
        return;
    };
    let ctx = code_health::mcp::Ctx { root, config: cfg };
    let texto = code_health::mcp::tool_snapshot(
        &ctx,
        &code_health::mcp::params::SnapshotParams {
            label: None,
            refresh: None,
        },
    );
    assert!(!texto.is_error(), "{:?}", texto.render(200));
    let loja = Store::open(&ctx.root).unwrap();
    for scope in ["repo", "lang"] {
        let chaves = loja.chaves(Some(scope)).unwrap();
        assert!(
            chaves.contains(&"fn_max_lines".to_string()),
            "{scope}: {chaves:?}"
        );
        assert!(
            chaves.contains(&"fns_over_limit".to_string()),
            "{scope}: {chaves:?}"
        );
    }
    let serie = loja.serie("fn_max_lines", "repo", ".", 10).unwrap();
    assert_eq!(serie.len(), 1);
    assert!(serie[0].valor > 100.0, "{}", serie[0].valor);
    let serie_dart = loja.serie("fn_max_lines", "lang", "Dart", 10).unwrap();
    assert_eq!(serie_dart.len(), 1);
}

/// `largest_units kind=function` no mini: `classifica` no topo, dentro do
/// teto de 1.000 tokens.
#[test]
fn largest_units_function_no_mini() {
    let Some((_tmp, root, cfg, _loja)) = ctx_mini() else {
        return;
    };
    let ctx = code_health::mcp::Ctx { root, config: cfg };
    let texto = code_health::mcp::tool_largest_units(
        &ctx,
        &LargestUnitsParams {
            common: code_health::mcp::params::Common {
                path: None,
                top_n: None,
            },
            kind: Some("function".to_string()),
            lang: None,
        },
    );
    assert!(!texto.is_error());
    let corpo = texto.render(LARGEST_UNITS_BUDGET_TOKENS);
    assert!(
        code_health::budget::estimate_tokens(&corpo) <= LARGEST_UNITS_BUDGET_TOKENS,
        "{corpo}"
    );
    assert!(corpo.contains("classifica"), "{corpo}");
    // A primeira da lista é a maior (`rust/src/big.rs:3`).
    let primeira = corpo
        .lines()
        .find(|l| l.starts_with("1. "))
        .expect("lista numerada");
    assert!(primeira.contains("rust/src/big.rs"), "{primeira}");
}
