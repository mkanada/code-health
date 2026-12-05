//! Cliente do Ollama local (`/api/embed`), P11.
//!
//! Só fala com a própria máquina: `Ollama::novo` recusa qualquer host que
//! não seja `localhost`, `127.0.0.1` ou `::1`, e só aceita `http` (o
//! `reqwest` está sem TLS de propósito). Nada aqui baixa modelo sozinho:
//! modelo ausente vira aviso com a dica `ollama pull <nome>`.
//!
//! O cliente é *blocking*: não o construa, use nem descarte dentro de um
//! runtime tokio (o `Drop` interno do `reqwest` entra em pânico). O `snapshot`
//! da CLI roda num thread dedicado e o MCP usa `spawn_blocking`; o teste
//! `blocking_sob_tokio_via_spawn_blocking` trava esse padrão.

use std::time::Duration;

/// Teto de caracteres do texto normalizado por entrada (cabe no contexto do
/// modelo; o que passar é cortado e contado como `truncated`).
pub const LIMITE_CHARS: usize = 6_000;

/// Timeout de um lote de embeddings (o primeiro embedding é lento).
const TIMEOUT_LOTE: Duration = Duration::from_secs(120);

/// Conexão com um Ollama local + modelo já escolhido.
pub struct Ollama {
    base: String,
    model: String,
    client: reqwest::blocking::Client,
}

/// Resultado do `check`: ou está pronto, ou diz por que a semântica pula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OllamaStatus {
    Pronto { version: String },
    ForaDoAr(String),
    ModeloAusente(String),
}

impl Ollama {
    /// Valida a URL (só localhost via http) e monta o cliente.
    pub fn novo(base_url: &str, model: &str) -> anyhow::Result<Self> {
        let base = base_url.trim().trim_end_matches('/').to_string();
        let resto = base.strip_prefix("http://").ok_or_else(|| {
            anyhow::anyhow!("ollama_url deve ser http://localhost... (sem TLS): veio {base_url:?}")
        })?;
        // Autoridade até a próxima `/` (`http://host:porta/...`).
        let autoridade = resto.split('/').next().unwrap_or("");
        // Tira a porta (`:11434` no fim) e os colchetes do IPv6.
        let sem_porta = autoridade
            .rsplit_once(':')
            .filter(|(_, p)| p.chars().all(|c| c.is_ascii_digit()))
            .map(|(h, _)| h)
            .unwrap_or(autoridade);
        let host = sem_porta.trim_matches(|c| c == '[' || c == ']');
        let local = host == "localhost" || host == "127.0.0.1" || host.contains("::1");
        if !local {
            anyhow::bail!(
                "o Ollama é só local: host {host:?} recusado (use localhost, 127.0.0.1 ou ::1)"
            );
        }
        let client = reqwest::blocking::Client::builder()
            .timeout(TIMEOUT_LOTE)
            .build()?;
        Ok(Self {
            base,
            model: model.to_string(),
            client,
        })
    }

    /// Base (`http://localhost:11434`, sem barra final).
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Nome do modelo configurado.
    pub fn modelo(&self) -> &str {
        &self.model
    }

    /// `GET /api/version` e `/api/tags`: diz se dá para embedar.
    pub fn check(&self) -> anyhow::Result<OllamaStatus> {
        let versao_url = format!("{}/api/version", self.base);
        let versao: serde_json::Value = match self.client.get(&versao_url).send() {
            Ok(r) => match r.json() {
                Ok(v) => v,
                Err(e) => return Ok(OllamaStatus::ForaDoAr(format!("resposta inválida: {e:#}"))),
            },
            Err(e) => return Ok(OllamaStatus::ForaDoAr(format!("fora do ar: {e:#}"))),
        };
        let version = versao
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        let tags_url = format!("{}/api/tags", self.base);
        let tags: serde_json::Value = match self.client.get(&tags_url).send() {
            Ok(r) => match r.json() {
                Ok(v) => v,
                Err(e) => return Ok(OllamaStatus::ForaDoAr(format!("resposta inválida: {e:#}"))),
            },
            Err(e) => return Ok(OllamaStatus::ForaDoAr(format!("fora do ar: {e:#}"))),
        };
        let modelos: Vec<&str> = tags
            .get("models")
            .and_then(|m| m.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.get("name").and_then(|n| n.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        // O Ollama lista `nome:tag`; vale o nome exato ou sem a tag.
        let presente = modelos.iter().any(|n| {
            *n == self.model
                || n.split(':').next().is_some_and(|base| base == self.model)
                || *n == format!("{}:latest", self.model)
        });
        if presente {
            Ok(OllamaStatus::Pronto { version })
        } else {
            Ok(OllamaStatus::ModeloAusente(self.model.clone()))
        }
    }

    /// `POST /api/embed` com `truncate: true`; devolve um vetor por entrada,
    /// sempre com norma 1 (o P01 mostrou ~1,0 nos dois modelos, mas o custo
    /// de conferir é baixo e garante o cosseno por produto escalar).
    pub fn embed(&self, inputs: &[&str]) -> anyhow::Result<Vec<Vec<f32>>> {
        if inputs.is_empty() {
            return Ok(Vec::new());
        }
        let url = format!("{}/api/embed", self.base);
        let corpo = serde_json::json!({
            "model": self.model,
            "input": inputs,
            "truncate": true,
        });
        let resp = self
            .client
            .post(&url)
            .json(&corpo)
            .send()
            .map_err(|e| anyhow::anyhow!("Ollama fora do ar em {}: {e:#}", self.base))?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            anyhow::bail!(
                "modelo {:?} não baixado (rode `ollama pull {}`)",
                self.model,
                self.model
            );
        }
        if !resp.status().is_success() {
            let status = resp.status();
            let trecho: String = resp.text().unwrap_or_default().chars().take(200).collect();
            anyhow::bail!("Ollama devolveu {status}: {trecho}");
        }
        let valor: serde_json::Value = resp.json()?;
        let lista = valor
            .get("embeddings")
            .and_then(|v| v.as_array())
            .ok_or_else(|| anyhow::anyhow!("resposta do /api/embed sem `embeddings`"))?;
        if lista.len() != inputs.len() {
            anyhow::bail!(
                "Ollama devolveu {} vetores para {} entradas",
                lista.len(),
                inputs.len()
            );
        }
        let mut saida = Vec::with_capacity(lista.len());
        for v in lista {
            let mut nums: Vec<f32> = serde_json::from_value(v.clone())?;
            normaliza(&mut nums);
            saida.push(nums);
        }
        Ok(saida)
    }
}

/// Corta o texto em `LIMITE_CHARS` caracteres (borda de char); devolve o
/// corte e se cortou (a unidade conta como `truncated`).
pub fn corta(texto: &str) -> (&str, bool) {
    if texto.chars().count() <= LIMITE_CHARS {
        return (texto, false);
    }
    let mut fim = 0usize;
    for (i, c) in texto.char_indices() {
        if texto[..i].chars().count() >= LIMITE_CHARS {
            break;
        }
        fim = i + c.len_utf8();
    }
    (&texto[..fim], true)
}

/// Norma 1 no lugar (vetor zerado continua zerado, sem NaN).
fn normaliza(v: &mut [f32]) {
    let norma = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norma > 0.0 {
        for x in v.iter_mut() {
            *x /= norma;
        }
    }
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

    /// Sobe um HTTP falso: `rotear(path, corpo) -> (status, corpo_resposta)`.
    /// Devolve o endereço e o que cada chamada recebeu (`path` + corpo).
    #[allow(clippy::type_complexity)]
    fn sobe<F>(rotear: F) -> (String, Arc<Mutex<Vec<(String, String)>>>, Arc<AtomicUsize>)
    where
        F: Fn(&str, &str) -> (u16, String) + Send + Sync + 'static,
    {
        let ouvindo = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = ouvindo.local_addr().unwrap().to_string();
        let recebidos: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
        let chamadas: Arc<AtomicUsize> = Arc::default();
        let rec = Arc::clone(&recebidos);
        let n = Arc::clone(&chamadas);
        std::thread::spawn(move || {
            for mut conn in ouvindo.incoming().flatten() {
                // Lê até o fim dos cabeçalhos.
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
                let path = cabeca
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("")
                    .to_string();
                n.fetch_add(1, Ordering::SeqCst);
                rec.lock().unwrap().push((path.clone(), corpo.clone()));
                let (status, resp) = rotear(&path, &corpo);
                let texto_status = if status == 200 { "OK" } else { "Not Found" };
                let resposta = format!(
                    "HTTP/1.1 {status} {texto_status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
                    resp.len()
                );
                use std::io::Write;
                let _ = conn.write_all(resposta.as_bytes());
            }
        });
        (addr, recebidos, chamadas)
    }

    fn ollama_para(addr: &str, model: &str) -> Ollama {
        Ollama::novo(&format!("http://{addr}"), model).unwrap()
    }

    /// Critério 2a: monta o pedido certo, lê a resposta e normaliza.
    #[test]
    fn embed_pedido_resposta_e_norma() {
        let (addr, recebidos, _) = sobe(|path, _| {
            assert_eq!(path, "/api/embed");
            (
                200,
                r#"{"embeddings": [[3.0, 4.0], [1.0, 0.0]]}"#.to_string(),
            )
        });
        let ollama = ollama_para(&addr, "modelo-teste");
        let vetores = ollama.embed(&["fn a() {}", "fn b() {}"]).unwrap();
        assert_eq!(vetores.len(), 2);
        // [3,4] virou [0.6,0.8] (norma 1); [1,0] continua.
        assert!((vetores[0][0] - 0.6).abs() < 1e-6, "{:?}", vetores[0]);
        assert!((vetores[0][1] - 0.8).abs() < 1e-6, "{:?}", vetores[0]);
        assert!((vetores[1][0] - 1.0).abs() < 1e-6, "{:?}", vetores[1]);
        for v in &vetores {
            let norma = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((norma - 1.0).abs() < 1e-6, "{v:?}");
        }
        // O pedido levou modelo, as duas entradas e `truncate: true`.
        let rec = recebidos.lock().unwrap();
        assert_eq!(rec.len(), 1);
        let pedido: serde_json::Value = serde_json::from_str(&rec[0].1).unwrap();
        assert_eq!(pedido["model"], "modelo-teste");
        assert_eq!(pedido["input"].as_array().unwrap().len(), 2);
        assert_eq!(pedido["truncate"], true);
    }

    /// Critério 2b: 404 vira dica de `ollama pull`, não erro genérico.
    #[test]
    fn embed_404_diz_ollama_pull() {
        let (addr, _, _) = sobe(|_, _| (404, r#"{"error": "model not found"}"#.to_string()));
        let ollama = ollama_para(&addr, "modelo-que-falta");
        let erro = ollama.embed(&["x"]).unwrap_err();
        let msg = format!("{erro:#}");
        assert!(msg.contains("ollama pull modelo-que-falta"), "{msg}");
    }

    /// Critério 2c: conexão recusada vira \"fora do ar\".
    #[test]
    fn embed_conexao_recusada() {
        // Porta provavelmente fechada (sem nada ouvindo).
        let ollama =
            Ollama::novo("http://127.0.0.1:9", "m").expect("host local passa na validação");
        let erro = ollama.embed(&["x"]).unwrap_err();
        assert!(format!("{erro:#}").contains("fora do ar"), "{erro:#}");
    }

    /// Critério 2d: `check` distingue pronto, fora do ar e modelo ausente.
    #[test]
    fn check_pronto_e_modelo_ausente() {
        let (addr, _, _) = sobe(|path, _| match path {
            "/api/version" => (200, r#"{"version": "0.11.8"}"#.to_string()),
            "/api/tags" => (200, r#"{"models": [{"name": "outro:latest"}]}"#.to_string()),
            _ => (404, "{}".to_string()),
        });
        let ollama = ollama_para(&addr, "modelo-que-falta");
        assert_eq!(
            ollama.check().unwrap(),
            OllamaStatus::ModeloAusente("modelo-que-falta".to_string())
        );
        let ollama2 = ollama_para(&addr, "outro");
        assert_eq!(
            ollama2.check().unwrap(),
            OllamaStatus::Pronto {
                version: "0.11.8".to_string()
            }
        );
    }

    #[test]
    fn check_fora_do_ar() {
        let ollama = Ollama::novo("http://127.0.0.1:9", "m").unwrap();
        assert!(matches!(ollama.check().unwrap(), OllamaStatus::ForaDoAr(_)));
    }

    /// Critério 3: host não-local é recusado na construção.
    #[test]
    fn host_nao_local_recusado() {
        for url in [
            "http://192.168.0.10:11434",
            "http://example.com:11434",
            "https://localhost:11434",
            "localhost:11434",
        ] {
            let Err(erro) = Ollama::novo(url, "m") else {
                panic!("{url} devia ser recusado");
            };
            let msg = format!("{erro:#}");
            assert!(
                msg.contains("recusado") || msg.contains("http://localhost"),
                "{url}: {msg}"
            );
        }
        for url in [
            "http://localhost:11434",
            "http://localhost:11434/",
            "http://127.0.0.1:11434",
            "http://[::1]:11434",
        ] {
            assert!(Ollama::novo(url, "m").is_ok(), "{url}");
        }
    }

    #[test]
    fn corta_no_limite() {
        let curto = "x".repeat(100);
        let (inteiro, cortou) = corta(&curto);
        assert!(!cortou);
        assert_eq!(inteiro.len(), 100);
        let longo = "é".repeat(7_000); // multibyte: corta por char, não por byte
        let (pedaco, cortou) = corta(&longo);
        assert!(cortou);
        assert_eq!(pedaco.chars().count(), LIMITE_CHARS);
        assert!(pedaco.is_char_boundary(pedaco.len()));
    }

    /// O cliente blocking não pode viver dentro do runtime tokio (o `Drop`
    /// do `reqwest` entra em pânico); o padrão suportado é `spawn_blocking`
    /// (MCP) ou thread dedicado (CLI). Este teste trava o padrão.
    #[tokio::test]
    async fn blocking_sob_tokio_via_spawn_blocking() {
        let (addr, _, _) = sobe(|_, _| (200, r#"{"embeddings": [[1.0, 0.0]]}"#.to_string()));
        let vetores = tokio::task::spawn_blocking(move || {
            let ollama = Ollama::novo(&format!("http://{addr}"), "m").unwrap();
            ollama.embed(&["fn f() {}"])
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(vetores.len(), 1);
    }
}
