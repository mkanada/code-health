//! Cache de vetores `(hash, modelo) → vetor` no SQLite (P11).
//!
//! O vetor sai como BLOB de `f32` little-endian (`dim * 4` bytes, com `dim`
//! gravado junto). Unidades com o mesmo hash (texto normalizado igual)
//! compartilham o vetor; trocar de modelo não apaga os vetores do outro.

use std::collections::HashSet;
use std::time::Instant;

use crate::semantic::ollama::{self, Ollama};
use crate::store::{Store, UnidadeGravada};

/// Resultado de uma rodada de [`ensure_vectors`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedStats {
    /// Unidades elegíveis distintas (por hash).
    pub needed: usize,
    /// Já estavam no banco para este modelo.
    pub cached: usize,
    /// Foram ao modelo nesta chamada.
    pub embedded: usize,
    /// Entradas cortadas em [`ollama::LIMITE_CHARS`] antes de enviar.
    pub truncated: usize,
    /// Tokens estimados do que foi embedado ([`crate::budget`]).
    pub tokens_est: usize,
    pub elapsed: std::time::Duration,
}

/// Unidades que podem ir ao vetor: função/método, sem `excluded`, e sem
/// teste quando `skip_tests` (o padrão da config).
pub fn elegiveis(units: &[UnidadeGravada], skip_tests: bool) -> Vec<&UnidadeGravada> {
    units
        .iter()
        .filter(|u| {
            (u.kind == "function" || u.kind == "method")
                && !u.excluded
                && !(skip_tests && u.is_test)
        })
        .collect()
}

/// Garante um vetor por hash elegível: consulta o que falta para este
/// modelo, manda só as faltantes em lotes e grava cada lote numa transação
/// (se cair no meio, o que foi gravado fica). Nada a fazer = zero chamadas.
pub fn ensure_vectors(
    store: &mut Store,
    ollama: &Ollama,
    units: &[UnidadeGravada],
    batch_size: usize,
    skip_tests: bool,
) -> anyhow::Result<EmbedStats> {
    let inicio = Instant::now();
    // Distintas por hash (mesmo texto compartilha o vetor), em ordem estável.
    let mut vistos = HashSet::new();
    let mut alvos: Vec<&UnidadeGravada> = Vec::new();
    for u in elegiveis(units, skip_tests) {
        if vistos.insert(u.hash.clone()) {
            alvos.push(u);
        }
    }
    let needed = alvos.len();
    let presentes = store.vetores_presentes(ollama.modelo())?;
    let faltantes: Vec<&UnidadeGravada> = alvos
        .into_iter()
        .filter(|u| !presentes.contains(&u.hash))
        .collect();
    let mut stats = EmbedStats {
        needed,
        cached: needed - faltantes.len(),
        embedded: 0,
        truncated: 0,
        tokens_est: 0,
        elapsed: std::time::Duration::ZERO,
    };
    if faltantes.is_empty() {
        return Ok(stats);
    }
    let lote = batch_size.max(1);
    let total = faltantes.len();
    let mut feitos = 0usize;
    for bloco in faltantes.chunks(lote) {
        let mut entradas: Vec<&str> = Vec::with_capacity(bloco.len());
        let mut cortadas = 0usize;
        for u in bloco {
            let (texto, cortou) = ollama::corta(&u.normalized);
            entradas.push(texto);
            cortadas += usize::from(cortou);
        }
        stats.tokens_est += entradas
            .iter()
            .map(|t| crate::budget::estimate_tokens(t))
            .sum::<usize>();
        let vetores = ollama.embed(&entradas)?;
        let pares: Vec<(&str, &[f32])> = bloco
            .iter()
            .zip(vetores.iter())
            .map(|(u, v)| (u.hash.as_str(), v.as_slice()))
            .collect();
        store.gravar_vetores(ollama.modelo(), &pares)?;
        stats.embedded += bloco.len();
        stats.truncated += cortadas;
        feitos += bloco.len();
        tracing::info!("embeddings: {feitos}/{total} ({}%)", feitos * 100 / total);
    }
    stats.elapsed = inicio.elapsed();
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    /// HTTP falso que devolve um vetor `[0.0, 1.0]` por entrada e anota
    /// quantas entradas cada chamada levou.
    fn sobe() -> (String, Arc<AtomicUsize>, Arc<Mutex<Vec<usize>>>) {
        let ouvindo = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = ouvindo.local_addr().unwrap().to_string();
        let chamadas: Arc<AtomicUsize> = Arc::default();
        let lotes: Arc<Mutex<Vec<usize>>> = Arc::default();
        let n = Arc::clone(&chamadas);
        let lotes_t = Arc::clone(&lotes);
        std::thread::spawn(move || {
            for mut conn in ouvindo.incoming().flatten() {
                let mut bruto = Vec::new();
                let mut pedaco = [0u8; 4096];
                loop {
                    match conn.read(&mut pedaco) {
                        Ok(0) => break,
                        Ok(k) => {
                            bruto.extend_from_slice(&pedaco[..k]);
                            if bruto.windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                let fim = bruto
                    .windows(4)
                    .position(|w| w == b"\r\n\r\n")
                    .map(|i| i + 4)
                    .unwrap_or(bruto.len());
                let cabeca = String::from_utf8_lossy(&bruto[..fim]).to_string();
                let tamanho = cabeca
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("Content-Length:")
                            .or_else(|| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                while bruto.len() < fim + tamanho {
                    match conn.read(&mut pedaco) {
                        Ok(0) => break,
                        Ok(k) => bruto.extend_from_slice(&pedaco[..k]),
                        Err(_) => break,
                    }
                }
                let corpo =
                    String::from_utf8_lossy(&bruto[fim..fim + tamanho.min(bruto.len() - fim)])
                        .to_string();
                let pedido: serde_json::Value = serde_json::from_str(&corpo).unwrap();
                let m = pedido["input"].as_array().map(|a| a.len()).unwrap_or(0);
                n.fetch_add(1, Ordering::SeqCst);
                lotes_t.lock().unwrap().push(m);
                let resp = format!("{{\"embeddings\": [{}]}}", vec!["[0.0, 1.0]"; m].join(", "));
                let resposta = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
                    resp.len()
                );
                use std::io::Write;
                let _ = conn.write_all(resposta.as_bytes());
            }
        });
        (addr, chamadas, lotes)
    }

    fn unidade(hash: &str, normalized: &str) -> UnidadeGravada {
        UnidadeGravada {
            hash: hash.to_string(),
            lang: "rust".to_string(),
            path: format!("src/{hash}.rs"),
            name: Some("f".to_string()),
            kind: "function".to_string(),
            start_line: 1,
            end_line: 3,
            loc: 3,
            ast_nodes: 10,
            signature: Some("fn f()".to_string()),
            normalized: normalized.to_string(),
            parent: None,
            excluded: false,
            is_test: false,
        }
    }

    fn loja_tmp() -> (tempfile::TempDir, Store) {
        let tmp = tempfile::tempdir().unwrap();
        let root = crate::root::Root::new(tmp.path());
        let loja = Store::open(&root).unwrap();
        (tmp, loja)
    }

    fn ollama_para(addr: &str) -> Ollama {
        Ollama::novo(&format!("http://{addr}"), "modelo-teste").unwrap()
    }

    /// Critério 4: segunda `ensure_vectors` sem mudança faz zero chamadas;
    /// alterar uma função faz uma chamada com uma entrada; duas unidades de
    /// mesmo hash geram uma entrada só.
    #[test]
    fn cache_so_embeda_o_que_falta() {
        let (_tmp, mut loja) = loja_tmp();
        let (addr, chamadas, lotes) = sobe();
        let ollama = ollama_para(&addr);

        let u1 = unidade("h1", "fn a () { 1 }");
        let u2 = unidade("h2", "fn b () { 2 }");
        let s1 = ensure_vectors(&mut loja, &ollama, &[u1.clone(), u2.clone()], 32, true).unwrap();
        assert_eq!((s1.needed, s1.cached, s1.embedded), (2, 0, 2));
        assert_eq!(chamadas.load(Ordering::SeqCst), 1);
        assert_eq!(*lotes.lock().unwrap(), vec![2]);

        // Nada mudou: zero chamadas, tudo do cache.
        let s2 = ensure_vectors(&mut loja, &ollama, &[u1.clone(), u2.clone()], 32, true).unwrap();
        assert_eq!((s2.needed, s2.cached, s2.embedded), (2, 2, 0));
        assert_eq!(chamadas.load(Ordering::SeqCst), 1);

        // Uma função mudou (hash novo): uma chamada com uma entrada.
        let u2b = unidade("h3", "fn b () { 3 }");
        let s3 = ensure_vectors(&mut loja, &ollama, &[u1.clone(), u2b.clone()], 32, true).unwrap();
        assert_eq!((s3.needed, s3.cached, s3.embedded), (2, 1, 1));
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
        assert_eq!(*lotes.lock().unwrap(), vec![2, 1]);

        // Mesmo hash em dois arquivos: uma entrada só.
        let (_tmp2, mut loja2) = loja_tmp();
        let antes = chamadas.load(Ordering::SeqCst);
        let copia_a = unidade("hx", "fn copia () { 9 }");
        let mut copia_b = unidade("hx", "fn copia () { 9 }");
        copia_b.path = "src/outro.rs".to_string();
        let s4 = ensure_vectors(&mut loja2, &ollama, &[copia_a, copia_b], 32, true).unwrap();
        assert_eq!((s4.needed, s4.cached, s4.embedded), (1, 0, 1));
        assert_eq!(chamadas.load(Ordering::SeqCst) - antes, 1);
        assert_eq!(lotes.lock().unwrap().last(), Some(&1));
    }

    /// `excluded` e teste ficam fora; entrada longa é cortada em 6.000.
    #[test]
    fn filtro_e_truncamento() {
        let (_tmp, mut loja) = loja_tmp();
        let (addr, chamadas, _) = sobe();
        let ollama = ollama_para(&addr);

        let mut exc = unidade("he", "fn e () {}");
        exc.excluded = true;
        let mut tst = unidade("ht", "fn t () {}");
        tst.is_test = true;
        let s = ensure_vectors(&mut loja, &ollama, &[exc, tst], 32, true).unwrap();
        assert_eq!((s.needed, s.embedded), (0, 0));
        assert_eq!(chamadas.load(Ordering::SeqCst), 0);

        // Com `skip_tests = false`, o teste entra.
        let mut tst2 = unidade("ht", "fn t () {}");
        tst2.is_test = true;
        let s = ensure_vectors(&mut loja, &ollama, &[tst2], 32, false).unwrap();
        assert_eq!(s.embedded, 1);

        // Entrada de 7.000 chars: corta e marca.
        let (_tmp2, mut loja2) = loja_tmp();
        let grande = unidade("hg", &"x".repeat(7_000));
        let s = ensure_vectors(&mut loja2, &ollama, &[grande], 32, true).unwrap();
        assert_eq!((s.embedded, s.truncated), (1, 1));
        let (dim, v) = loja2.vetor("hg", "modelo-teste").unwrap().unwrap();
        assert_eq!((dim, v.len()), (2, 2));
        let norma = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norma - 1.0).abs() < 1e-6, "{v:?}");
    }
}
