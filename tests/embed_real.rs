mod common;

use code_health::{config::Config, root::Root, store::Store};

/// Teste real (critério 5 do P11): requer `ollama serve` de pé e o modelo
/// baixado (`ollama pull unclemusclez/jina-embeddings-v2-base-code`).
/// Rode à mão com: `cargo test --test embed_real -- --ignored`.
#[test]
#[ignore]
fn mini_com_ollama_jina() {
    let model = "unclemusclez/jina-embeddings-v2-base-code";
    let (_tmp, caminho) = common::copy_mini();
    let root = Root::new(&caminho);
    let mut cfg = Config::default();
    cfg.semantic.model = model.to_string();
    let mut loja = Store::open(&root).unwrap();
    code_health::units::refresh_units(&root, &cfg, &mut loja).unwrap();
    let funcoes = loja.funcoes().unwrap();
    assert!(!funcoes.is_empty());

    let ollama = code_health::semantic::Ollama::novo("http://localhost:11434", model).unwrap();
    match ollama.check().unwrap() {
        code_health::semantic::OllamaStatus::Pronto { version } => {
            println!("ollama {version}, modelo {model}");
        }
        outro => panic!("ollama não pronto: {outro:?}"),
    }
    let stats =
        code_health::semantic::ensure_vectors(&mut loja, &ollama, &funcoes, 32, true).unwrap();
    println!(
        "needed={} cached={} embedded={} truncated={} tokens~{}",
        stats.needed, stats.cached, stats.embedded, stats.truncated, stats.tokens_est
    );
    assert!(stats.embedded > 0, "mini devia embedar algo: {stats:?}");

    // Dimensão do P01 (768) e norma 1 ± 1e-3 em todos os vetores.
    for u in code_health::semantic::elegiveis(&funcoes, true) {
        let (dim, v) = loja
            .vetor(&u.hash, model)
            .unwrap()
            .unwrap_or_else(|| panic!("sem vetor para {}", u.hash));
        assert_eq!(dim, 768, "{}", u.hash);
        assert_eq!(v.len(), 768, "{}", u.hash);
        let norma = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norma - 1.0).abs() < 1e-3, "{}: norma {norma}", u.hash);
    }

    // Segunda rodada: tudo do cache, zero chamadas.
    let stats2 =
        code_health::semantic::ensure_vectors(&mut loja, &ollama, &funcoes, 32, true).unwrap();
    assert_eq!((stats2.embedded, stats2.cached), (0, stats2.needed));
}
