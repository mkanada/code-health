//! Cache de resultados de coletores em `.code-health/cache/` (P05).
//!
//! Um arquivo por coletor e escopo: `<coletor>-<hash do path e dos
//! parâmetros>.json`, com `{collector, params, head, worktree, created,
//! elapsed_ms, data}`. Coletores lentos (P06/P07) leem o cache mesmo `Stale`;
//! os rápidos (`scc`, `git`, `jscpd`) rodam de novo quando não está `Fresh`.
//!
//! - `head`: `git rev-parse HEAD` (vazio sem git).
//! - `worktree`: blake3 da saída de `git status --porcelain=v1 -z` **mais** o
//!   `mtime` e o tamanho de cada arquivo listado (editar um arquivo já sujo
//!   muda o hash). Sem git: blake3 da lista `(caminho, mtime, tamanho)` dos
//!   arquivos não ignorados.
//! - Grava de forma atômica (arquivo temporário + `rename`).

use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{root::Root, runner};

/// Frescor do cache frente ao estado atual do repositório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Freshness {
    /// `head` e `worktree` iguais aos gravados.
    Fresh,
    /// Algo mudou; `age` é o tempo desde a gravação.
    Stale { age: Duration },
    /// Sem arquivo (ou ilegível: regrava na próxima chamada).
    Missing,
}

impl Freshness {
    pub fn is_fresh(&self) -> bool {
        matches!(self, Freshness::Fresh)
    }
}

/// Envelope gravado no JSON (o `data` é o relatório do coletor).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Envelope {
    collector: String,
    params: serde_json::Value,
    head: String,
    worktree: String,
    created: String,
    elapsed_ms: u64,
    data: serde_json::Value,
}

/// Resultado da política `slow` (P05): dados que podem vir de um cache
/// `Stale`, mais o aviso de idade para a tool mostrar.
#[derive(Debug, Clone)]
pub struct DadoLento<T> {
    pub dados: T,
    pub aviso_stale: Option<String>,
}

/// Aviso de idade para cache `Stale`: `dados do clippy de há 3 h
/// (use refresh=true para atualizar)`.
pub fn aviso_stale(coletor: &str, idade: Duration) -> String {
    format!(
        "dados do {coletor} de {} (use refresh=true para atualizar)",
        idade_humana(idade)
    )
}

/// Leitura do cache com o frescor já calculado.
#[derive(Debug)]
pub struct Leitura<T> {
    pub dados: T,
    pub frescor: Freshness,
    /// Tempo desde a gravação (zero se `Fresh` acabou de gravar... na
    /// prática, segundos; serve para o aviso `há N h` dos coletores lentos).
    pub idade: Duration,
    pub caminho: PathBuf,
}

/// Chave estável do escopo + parâmetros: blake3 hexadecimal.
pub fn chave(escopo_rel: &str, params: &serde_json::Value) -> String {
    let params_str = serde_json::to_string(params).unwrap_or_else(|_| format!("{params:?}"));
    let mut h = blake3::Hasher::new();
    h.update(escopo_rel.as_bytes());
    h.update(b"\n");
    h.update(params_str.as_bytes());
    h.finalize().to_hex().to_string()
}

/// Caminho do cache (cria `.code-health/cache/` se preciso).
pub fn caminho(root: &Root, coletor: &str, chave: &str) -> anyhow::Result<PathBuf> {
    let dir = root.data_dir()?.join("cache");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(format!("{coletor}-{chave}.json")))
}

/// Grava o envelope de forma atômica; devolve o caminho.
#[allow(clippy::too_many_arguments)]
pub fn gravar<T: Serialize>(
    root: &Root,
    coletor: &str,
    chave: &str,
    params: &serde_json::Value,
    head: &str,
    worktree: &str,
    elapsed_ms: u64,
    dados: &T,
) -> anyhow::Result<PathBuf> {
    let destino = caminho(root, coletor, chave)?;
    let envelope = Envelope {
        collector: coletor.to_string(),
        params: params.clone(),
        head: head.to_string(),
        worktree: worktree.to_string(),
        created: unix_para_rfc3339(agora_unix()),
        elapsed_ms,
        data: serde_json::to_value(dados)?,
    };
    let texto = serde_json::to_string_pretty(&envelope)?;
    // Temporário único no mesmo diretório (o `rename` é atômico nele).
    let tmp = destino.with_extension(format!("tmp-{}-{}", std::process::id(), contador_tmp()));
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, &destino)?;
    Ok(destino)
}

/// Lê o cache e calcula o frescor contra `head`/`worktree` atuais.
/// `None` = `Missing` (sem arquivo ou ilegível).
pub fn ler<T: DeserializeOwned>(root: &Root, coletor: &str, chave: &str) -> Option<Leitura<T>> {
    let caminho = root
        .data_dir()
        .ok()?
        .join("cache")
        .join(format!("{coletor}-{chave}.json"));
    let texto = std::fs::read_to_string(&caminho).ok()?;
    let envelope: Envelope = serde_json::from_str(&texto).ok()?;
    let dados: T = serde_json::from_value(envelope.data).ok()?;
    let criacao = rfc3339_para_unix(&envelope.created).unwrap_or(agora_unix());
    let idade = Duration::from_secs(agora_unix().saturating_sub(criacao));
    let frescor = if envelope.head == head_atual(root) && envelope.worktree == worktree_atual(root)
    {
        Freshness::Fresh
    } else {
        Freshness::Stale { age: idade }
    };
    Some(Leitura {
        dados,
        frescor,
        idade,
        caminho,
    })
}

/// SHA completo do `HEAD`; vazio sem git (o `worktree` cobre as mudanças).
pub fn head_atual(root: &Root) -> String {
    runner::run_tool(
        "git",
        &["rev-parse", "HEAD"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()
    .filter(|o| o.status == Some(0))
    .map(|o| o.stdout.trim().to_string())
    .filter(|s| !s.is_empty())
    .unwrap_or_default()
}

/// Hash do estado da árvore (ver docs do módulo).
pub fn worktree_atual(root: &Root) -> String {
    via_git(root).unwrap_or_else(|| via_varredura(root))
}

fn via_git(root: &Root) -> Option<String> {
    let saida = runner::run_tool(
        "git",
        &["status", "--porcelain=v1", "-z"],
        root.path(),
        Duration::from_secs(10),
        &[],
    )
    .ok()?;
    if saida.status != Some(0) {
        return None;
    }
    let mut h = blake3::Hasher::new();
    h.update(saida.stdout.as_bytes());
    for campo in saida.stdout.split('\0') {
        if campo.is_empty() {
            continue;
        }
        // `XY caminho` ou a parte `from` de um rename (vem sem prefixo).
        let caminhos = if campo.len() > 3 && campo.as_bytes()[2] == b' ' {
            campo[3..].to_string()
        } else {
            campo.to_string()
        };
        // Rename `orig -> novo`: considera os dois lados.
        for parte in caminhos.split(" -> ") {
            h.update(parte.as_bytes());
            h.update(b"\n");
            match std::fs::metadata(root.path().join(parte)) {
                Ok(m) => {
                    let (s, ns) = mtime_unix(&m);
                    h.update(&s.to_le_bytes());
                    h.update(&ns.to_le_bytes());
                    h.update(&m.len().to_le_bytes());
                }
                Err(_) => {
                    h.update(b"ausente");
                }
            }
        }
    }
    Some(h.finalize().to_hex().to_string())
}

fn mtime_unix(m: &std::fs::Metadata) -> (u64, u32) {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| (d.as_secs(), d.subsec_nanos()))
        .unwrap_or((0, 0))
}

/// Sem git: hash da lista `(caminho relativo, mtime, tamanho)` ordenada,
/// respeitando `.gitignore` e pulando `.git`/`.code-health`.
fn via_varredura(root: &Root) -> String {
    let mut entradas: Vec<(String, u64, u32, u64)> = Vec::new();
    let walker = ignore::WalkBuilder::new(root.path()).build();
    for item in walker.flatten() {
        let caminho = item.path();
        if caminho
            .components()
            .any(|c| c.as_os_str() == ".git" || c.as_os_str() == ".code-health")
        {
            continue;
        }
        let Ok(m) = item.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let rel = root.rel(caminho);
        if rel.is_empty() {
            continue;
        }
        let (s, ns) = mtime_unix(&m);
        entradas.push((rel, s, ns, m.len()));
    }
    entradas.sort_by(|a, b| a.0.cmp(&b.0));
    let mut h = blake3::Hasher::new();
    for (rel, s, ns, tam) in &entradas {
        h.update(rel.as_bytes());
        h.update(b"\n");
        h.update(&s.to_le_bytes());
        h.update(&ns.to_le_bytes());
        h.update(&tam.to_le_bytes());
    }
    h.finalize().to_hex().to_string()
}

/// `há 2 h`, `há 3 min`, `há 5 dias`: idade humana do aviso de cache velho.
pub fn idade_humana(idade: Duration) -> String {
    let s = idade.as_secs();
    if s < 60 {
        return format!("há {s} s");
    }
    if s < 3600 {
        return format!("há {} min", s / 60);
    }
    if s < 48 * 3600 {
        return format!("há {} h", s / 3600);
    }
    format!("há {} dias", s / 86400)
}

fn agora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn contador_tmp() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

/// Segundos desde a época → `2026-12-04T21:00:00Z` (UTC, sem dep de data).
fn unix_para_rfc3339(secs: u64) -> String {
    let dias = (secs / 86400) as i64;
    let resto = secs % 86400;
    let (a, m, d) = civil_de_dias(dias);
    format!(
        "{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        (resto % 3600) / 60,
        resto % 60
    )
}

/// Inverso do anterior (só o formato que gravamos); `None` se malformado.
fn rfc3339_para_unix(s: &str) -> Option<u64> {
    let s = s.strip_suffix('Z')?;
    let (data, hora) = s.split_once('T')?;
    let mut d = data.split('-');
    let (a, m, dia): (i64, i64, i64) = (
        d.next()?.parse().ok()?,
        d.next()?.parse().ok()?,
        d.next()?.parse().ok()?,
    );
    let mut h = hora.split(':');
    let (hh, mm, ss): (u64, u64, u64) = (
        h.next()?.parse().ok()?,
        h.next()?.parse().ok()?,
        h.next()?.parse().ok()?,
    );
    if d.next().is_some() || h.next().is_some() {
        return None;
    }
    let dias = dias_de_civil(a, m, dia)?;
    Some(dias * 86400 + hh * 3600 + mm * 60 + ss)
}

// Algoritmo dias↔civil de Howard Hinnant (domínio público).
fn civil_de_dias(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn dias_de_civil(a: i64, m: i64, d: i64) -> Option<u64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || a < 1970 {
        return None;
    }
    let y = if m <= 2 { a - 1 } else { a };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era as u64 * 146097 + doe as u64) - 719468)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git_repo() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::write(dir.join("a.txt"), "um\n").unwrap();
        corre(dir, &["init", "-q"]);
        corre(dir, &["add", "."]);
        corre(dir, &["commit", "-qm", "base"]);
        tmp
    }

    fn corre(dir: &std::path::Path, args: &[&str]) {
        let saida = Command::new("git")
            .current_dir(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "T")
            .env("GIT_AUTHOR_EMAIL", "t@x")
            .env("GIT_COMMITTER_NAME", "T")
            .env("GIT_COMMITTER_EMAIL", "t@x")
            .output()
            .expect("spawn git");
        assert!(saida.status.success(), "git {args:?}");
    }

    fn grava(root: &Root, chave: &str, dados: &serde_json::Value) -> PathBuf {
        let params = serde_json::json!({"min_tokens": 50});
        gravar(
            root,
            "jscpd",
            chave,
            &params,
            &head_atual(root),
            &worktree_atual(root),
            12,
            dados,
        )
        .expect("gravar")
    }

    #[test]
    fn grava_e_le_fresh_no_cache_dir() {
        let tmp = git_repo();
        let root = Root::new(tmp.path());
        let chave = chave("", &serde_json::json!({"min_tokens": 50}));
        let caminho = grava(&root, &chave, &serde_json::json!({"n": 1}));
        assert!(
            caminho.starts_with(tmp.path().join(".code-health").join("cache")),
            "{caminho:?}"
        );
        let texto = std::fs::read_to_string(&caminho).unwrap();
        let json: serde_json::Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(
            json.get("collector").and_then(|v| v.as_str()),
            Some("jscpd")
        );
        assert!(json.get("head").and_then(|v| v.as_str()).is_some());
        let leitura: Leitura<serde_json::Value> = ler(&root, "jscpd", &chave).expect("ler");
        assert!(leitura.frescor.is_fresh(), "{:?}", leitura.frescor);
        assert_eq!(leitura.dados, serde_json::json!({"n": 1}));
    }

    #[test]
    fn stale_apos_editar_rastreado_de_novo_e_commit() {
        let tmp = git_repo();
        let root = Root::new(tmp.path());
        let chave = chave("", &serde_json::json!({"x": 1}));
        grava(&root, &chave, &serde_json::json!(1));
        let antes: Leitura<serde_json::Value> = ler(&root, "jscpd", &chave).expect("ler");
        assert!(antes.frescor.is_fresh());

        // 1. Edita um arquivo rastreado (limpo → sujo).
        std::fs::write(tmp.path().join("a.txt"), "um\ndois\n").unwrap();
        let sujo: Option<Leitura<serde_json::Value>> = ler(&root, "jscpd", &chave);
        assert!(
            matches!(sujo, Some(ref l) if matches!(l.frescor, Freshness::Stale { .. })),
            "devia estar Stale após editar"
        );

        // 2. Edita de novo o mesmo arquivo já sujo (o status não muda, mas o
        // mtime+tamanho sim: continua Stale, com outro hash).
        let hash_sujo = worktree_atual(&root);
        std::fs::write(tmp.path().join("a.txt"), "um\ndois\ntres\n").unwrap();
        let sujo2: Leitura<serde_json::Value> = ler(&root, "jscpd", &chave).expect("ler");
        assert!(matches!(sujo2.frescor, Freshness::Stale { .. }));
        assert_ne!(
            hash_sujo,
            worktree_atual(&root),
            "mtime+tamanho deviam mudar"
        );

        // 3. Commita: o status volta a limpo, mas o `head` mudou.
        corre(tmp.path(), &["add", "."]);
        corre(tmp.path(), &["commit", "-qm", "muda"]);
        let depois: Leitura<serde_json::Value> = ler(&root, "jscpd", &chave).expect("ler");
        assert!(matches!(depois.frescor, Freshness::Stale { .. }));
    }

    #[test]
    fn missing_sem_arquivo() {
        let tmp = git_repo();
        let root = Root::new(tmp.path());
        let saida: Option<Leitura<serde_json::Value>> = ler(&root, "jscpd", "chave-que-nao-existe");
        assert!(saida.is_none());
    }

    #[test]
    fn json_ilegivel_vira_missing() {
        let tmp = git_repo();
        let root = Root::new(tmp.path());
        let chave = chave("", &serde_json::json!(1));
        let caminho = caminho(&root, "jscpd", &chave).unwrap();
        std::fs::write(&caminho, "{nao json").unwrap();
        let saida: Option<Leitura<serde_json::Value>> = ler(&root, "jscpd", &chave);
        assert!(saida.is_none());
    }

    #[test]
    fn sem_git_varredura_muda_com_edicao() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("a.txt"), "um\n").unwrap();
        let root = Root::new(tmp.path());
        // Sem `.git`, `head` é vazio e o hash vem da varredura.
        assert_eq!(head_atual(&root), "");
        let h1 = worktree_atual(&root);
        std::fs::write(tmp.path().join("a.txt"), "um\ndois\n").unwrap();
        assert_ne!(h1, worktree_atual(&root));
    }

    #[test]
    fn rfc3339_ida_e_volta() {
        assert_eq!(unix_para_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_para_unix("1970-01-01T00:00:00Z"), Some(0));
        // Ida e volta num instante qualquer.
        let agora = agora_unix();
        let texto = unix_para_rfc3339(agora);
        assert_eq!(rfc3339_para_unix(&texto), Some(agora));
        assert!(rfc3339_para_unix("lixo").is_none());
        assert!(rfc3339_para_unix("2026-13-01T00:00:00Z").is_none());
    }

    #[test]
    fn idade_humana_fala_portugues() {
        assert_eq!(idade_humana(Duration::from_secs(5)), "há 5 s");
        assert_eq!(idade_humana(Duration::from_secs(180)), "há 3 min");
        assert_eq!(idade_humana(Duration::from_secs(7200)), "há 2 h");
        assert_eq!(idade_humana(Duration::from_secs(5 * 86400)), "há 5 dias");
    }
}
