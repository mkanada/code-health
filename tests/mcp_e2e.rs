mod common;

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use wait_timeout::ChildExt;

/// Conversa JSON-RPC com o binário por stdio, uma mensagem por linha.
struct Sessao {
    filho: Child,
    stdin: ChildStdin,
    linhas: mpsc::Receiver<String>,
    proximo_id: u64,
}

impl Sessao {
    fn nova(caminho: &std::path::Path) -> Self {
        let exe = env!("CARGO_BIN_EXE_code-health");
        let mut filho = Command::new(exe)
            .arg("serve")
            .arg("--root")
            .arg(caminho)
            // Força logs para provar que nada vaza no stdout (item 6).
            .env("CODE_HEALTH_LOG", "debug")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn serve");
        let stdin = filho.stdin.take().expect("stdin");
        let stdout = filho.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let leitor = BufReader::new(stdout as ChildStdout);
            for linha in leitor.lines() {
                match linha {
                    Ok(l) => {
                        if tx.send(l).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            filho,
            stdin,
            linhas: rx,
            proximo_id: 1,
        }
    }

    fn envia(&mut self, texto: &str) {
        self.stdin.write_all(texto.as_bytes()).expect("write stdin");
        self.stdin.write_all(b"\n").expect("write nl");
        self.stdin.flush().expect("flush");
    }

    fn chama(&mut self, metodo: &str, params: serde_json::Value) -> serde_json::Value {
        let id = self.proximo_id;
        self.proximo_id += 1;
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": metodo,
            "params": params,
        });
        self.envia(&msg.to_string());
        self.le_resposta(id)
    }

    fn notifica(&mut self, metodo: &str) {
        let msg = serde_json::json!({"jsonrpc": "2.0", "method": metodo});
        self.envia(&msg.to_string());
    }

    fn le_resposta(&self, id: u64) -> serde_json::Value {
        let linha = self
            .linhas
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("sem resposta para id {id}"));
        confere_linha(&linha);
        let json: serde_json::Value = serde_json::from_str(&linha).expect("stdout JSON válido");
        assert_eq!(json.get("id").and_then(|v| v.as_u64()), Some(id));
        json
    }

    /// Fecha o stdin, espera saída 0 em menos de 2 s e confere que o resto
    /// do stdout também era só JSON (nenhum log vazou).
    fn fecha_e_espera(mut self) {
        drop(self.stdin);
        let status = self
            .filho
            .wait_timeout(Duration::from_secs(2))
            .expect("wait")
            .expect("saiu em menos de 2 s após fechar o stdin");
        assert!(status.success(), "serve saiu com {status}");
        while let Ok(linha) = self.linhas.recv_timeout(Duration::from_secs(2)) {
            confere_linha(&linha);
        }
    }
}

/// Toda linha do stdout é JSON válido com `"jsonrpc": "2.0"`.
fn confere_linha(linha: &str) {
    let json: serde_json::Value =
        serde_json::from_str(linha).unwrap_or_else(|_| panic!("stdout não-JSON: {linha:?}"));
    assert_eq!(
        json.get("jsonrpc").and_then(|v| v.as_str()),
        Some("2.0"),
        "sem jsonrpc 2.0: {linha:?}"
    );
}

/// `jscpd` no PATH? (o e2e do P05 pula a chamada sem ele).
fn which_jscpd() -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths)
        .map(|d| d.join("jscpd"))
        .any(|c| c.is_file())
}

/// `scc` no PATH? (o e2e do P04 pula a chamada sem ele).
fn which_scc() -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths)
        .map(|d| d.join("scc"))
        .any(|c| c.is_file())
}

#[test]
fn conversa_completa() {
    let (_tmp, caminho) = common::copy_mini();
    let mut sessao = Sessao::nova(&caminho);

    // 1. initialize + initialized.
    let resp = sessao.chama(
        "initialize",
        serde_json::json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "teste-e2e", "version": "0.0"},
        }),
    );
    let versao = resp
        .pointer("/result/protocolVersion")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(!versao.is_empty(), "sem protocolVersion: {resp}");
    eprintln!("protocolVersion negociada: {versao}");
    sessao.notifica("notifications/initialized");

    // 2. tools/list contém ping/health_summary/largest_units.
    let resp = sessao.chama("tools/list", serde_json::json!({}));
    let tools = resp
        .pointer("/result/tools")
        .and_then(|v| v.as_array())
        .expect("tools/list sem tools");
    let nomes: Vec<&str> = tools
        .iter()
        .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
        .collect();
    for esperado in [
        "ping",
        "health_summary",
        "largest_units",
        "duplicates_literal",
    ] {
        assert!(nomes.contains(&esperado), "sem tool {esperado}: {nomes:?}");
    }
    let ping = tools
        .iter()
        .find(|t| t.get("name").and_then(|n| n.as_str()) == Some("ping"))
        .expect("sem tool ping");
    let schema = ping.get("inputSchema").expect("ping sem inputSchema");
    for campo in ["path", "top_n"] {
        let tem = schema.pointer(&format!("/properties/{campo}")).is_some();
        assert!(tem, "inputSchema sem {campo}: {schema}");
    }

    // 3. tools/call ping → texto com code-health.
    let resp = sessao.chama(
        "tools/call",
        serde_json::json!({"name": "ping", "arguments": {}}),
    );
    let texto = resp
        .pointer("/result/content/0/text")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(
        texto.contains("code-health"),
        "ping sem code-health: {resp}"
    );
    assert_ne!(
        resp.pointer("/result/isError"),
        Some(&serde_json::Value::Bool(true)),
        "ping com isError: {resp}"
    );

    // 4. path fora da raiz → isError true.
    let resp = sessao.chama(
        "tools/call",
        serde_json::json!({"name": "ping", "arguments": {"path": "../.."}}),
    );
    assert_eq!(
        resp.pointer("/result/isError"),
        Some(&serde_json::Value::Bool(true)),
        "sem isError: {resp}"
    );

    // 5. health_summary no mini → texto com Totais por linguagem (P04).
    // Pula se o `scc` não estiver instalado.
    if which_scc() {
        let resp = sessao.chama(
            "tools/call",
            serde_json::json!({"name": "health_summary", "arguments": {}}),
        );
        let texto = resp
            .pointer("/result/content/0/text")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(
            texto.contains("Totais por linguagem"),
            "health_summary sem totais: {resp}"
        );
        // P05: a linha de duplicação vem junto (jscpd presente aqui).
        if which_jscpd() {
            assert!(
                texto.contains("Duplicação literal:"),
                "health_summary sem duplicação: {resp}"
            );
        }
        assert_ne!(
            resp.pointer("/result/isError"),
            Some(&serde_json::Value::Bool(true)),
            "health_summary com isError: {resp}"
        );
    } else {
        eprintln!("pulando: scc ausente");
    }

    // 6. duplicates_literal no mini → 2 pares plantados (P05).
    // Pula se o `jscpd` não estiver instalado.
    if which_jscpd() {
        let resp = sessao.chama(
            "tools/call",
            serde_json::json!({"name": "duplicates_literal", "arguments": {}}),
        );
        let texto = resp
            .pointer("/result/content/0/text")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(
            texto.contains("Duplicação literal:"),
            "duplicates_literal sem cabeçalho: {resp}"
        );
        assert_ne!(
            resp.pointer("/result/isError"),
            Some(&serde_json::Value::Bool(true)),
            "duplicates_literal com isError: {resp}"
        );
    } else {
        eprintln!("pulando: jscpd ausente");
    }

    // 7. Fecha o stdin → sai com 0 em menos de 2 s, só JSON no stdout.
    sessao.fecha_e_espera();
}
