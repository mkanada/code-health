//! Métricas e código sem uso pelo `dart_code_linter` (P07).
//!
//! Isolado neste arquivo (risco de abandono do pacote, ver especificação).
//!
//! Invocação: `dart run dart_code_linter:metrics …` quando o pacote já tem
//! o DCL como dev_dependency (e tem `package_config.json`); senão o global
//! `dart pub global run dart_code_linter:metrics …` (forma do P01). Se não
//! há como rodar sem alterar o projeto, `Unavailable` com a mensagem do
//! passo — o code-health nunca adiciona a dependência.
//!
//! Três comandos, cada um com seu cache `slow`: `analyze` (métricas por
//! função), `check-unused-files` e `check-unused-code`. O `analyze` grava o
//! JSON com `--json-path` num `TempDir` (o spinner do DCL polui o stdout);
//! os outros dois trazem o JSON no stdout misturado ao spinner — extrai do
//! primeiro `{` ao último `}`.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    collectors::{cache, dart_pkgs, exclude},
    config::Config,
    root::Root,
    runner,
};

/// Métrica de uma função/método Dart (P10 usa como fonte extra).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FnMetric {
    /// Relativo à raiz, com `/`.
    pub path: String,
    pub line: u32,
    pub name: String,
    pub cyclomatic: u32,
    pub nesting: u32,
    pub params: u32,
    pub lines: u32,
}

/// Métricas por função de um pacote (o que o cache `dart_metrics` guarda).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DartMetrics {
    pub funcoes: Vec<FnMetric>,
}

/// Arquivos Dart sem uso de um pacote (cache `dart_unused_files`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DartUnusedFiles {
    /// Relativos à raiz, com `/`, ordenados.
    pub arquivos: Vec<String>,
}

/// Membro Dart sem uso (cache `dart_unused_code`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DartUnusedMember {
    /// Relativo à raiz, com `/`.
    pub path: String,
    pub line: u32,
    pub name: String,
    pub kind: String,
}

/// Membros Dart sem uso de um pacote (cache `dart_unused_code`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DartUnusedCode {
    pub membros: Vec<DartUnusedMember>,
}

/// Como invocar o `dart_code_linter:metrics` num pacote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DclComo {
    /// `dart run dart_code_linter:metrics` (já é dev_dependency).
    DartRun,
    /// `dart pub global run dart_code_linter:metrics`.
    Global,
}

/// Resolve como rodar no pacote: `dart run` se já é dev_dependency (e o
/// `pub get` rodou), senão o global.
pub fn resolver(pacote: &Path) -> DclComo {
    if dart_pkgs::tem_dev_dep(pacote, "dart_code_linter") && dart_pkgs::tem_package_config(pacote) {
        DclComo::DartRun
    } else {
        DclComo::Global
    }
}

/// Mensagem fixa quando não há como rodar sem alterar o projeto.
pub fn indisponivel_msg() -> &'static str {
    "dart_code_linter não está no projeto; adicione como dev_dependency para ativar"
}

/// Falha dos coletores DCL: ferramenta ausente, lenta ou saída estranha.
#[derive(Debug, Error)]
pub enum CollectError {
    #[error("{0}")]
    Unavailable(String),
}

/// Métricas por função, com cache `slow` (mesma política do passo P06).
pub fn metricas_lento(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    como: DclComo,
    refresh: bool,
) -> Result<cache::DadoLento<DartMetrics>, CollectError> {
    lento(
        root,
        pacote,
        cfg,
        "dart_metrics",
        refresh,
        |root, pacote, cfg| {
            correr_metricas(root, pacote, cfg, dart_bin, como).and_then(|saida| {
                parse_metricas(&saida, &root.rel(pacote), &cfg.general.exclude)
                    .map(|funcoes| DartMetrics { funcoes })
            })
        },
        |relatorio, exclude| DartMetrics {
            funcoes: relatorio
                .funcoes
                .into_iter()
                .filter(|f| !exclude::excluido_por(&f.path, exclude))
                .collect(),
        },
    )
}

/// Arquivos sem uso, com cache `slow`.
pub fn arquivos_lento(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    como: DclComo,
    refresh: bool,
) -> Result<cache::DadoLento<DartUnusedFiles>, CollectError> {
    lento(
        root,
        pacote,
        cfg,
        "dart_unused_files",
        refresh,
        |root, pacote, cfg| {
            correr_unused(root, pacote, cfg, dart_bin, como, "check-unused-files").and_then(
                |saida| {
                    parse_unused_files(&saida, &root.rel(pacote), &cfg.general.exclude)
                        .map(|arquivos| DartUnusedFiles { arquivos })
                },
            )
        },
        |relatorio, exclude| DartUnusedFiles {
            arquivos: relatorio
                .arquivos
                .into_iter()
                .filter(|a| !exclude::excluido_por(a, exclude))
                .collect(),
        },
    )
}

/// Membros sem uso, com cache `slow`.
pub fn membros_lento(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    como: DclComo,
    refresh: bool,
) -> Result<cache::DadoLento<DartUnusedCode>, CollectError> {
    lento(
        root,
        pacote,
        cfg,
        "dart_unused_code",
        refresh,
        |root, pacote, cfg| {
            correr_unused(root, pacote, cfg, dart_bin, como, "check-unused-code").and_then(
                |saida| {
                    parse_unused_code(&saida, &root.rel(pacote), &cfg.general.exclude)
                        .map(|membros| DartUnusedCode { membros })
                },
            )
        },
        |relatorio, exclude| DartUnusedCode {
            membros: relatorio
                .membros
                .into_iter()
                .filter(|m| !exclude::excluido_por(&m.path, exclude))
                .collect(),
        },
    )
}

/// Esqueleto `slow` compartilhado pelos três comandos.
///
/// O cache guarda o relatório parseado (o JSON bruto do DCL é pesado —
/// dezenas de MB — e reparsear a cada leitura é lento). `rodar` executa e
/// já devolve parseado; `refiltrar` reaplica o `exclude` atual na leitura
/// do cache, igual ao `filtrar_excluidos` dos outros coletores.
fn lento<T>(
    root: &Root,
    pacote: &Path,
    cfg: &Config,
    coletor: &str,
    refresh: bool,
    rodar: impl FnOnce(&Root, &Path, &Config) -> Result<T, CollectError>,
    refiltrar: impl Fn(T, &[String]) -> T,
) -> Result<cache::DadoLento<T>, CollectError>
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    let rel = root.rel(pacote);
    let params = serde_json::json!({"exclude": cfg.general.exclude, "scope": rel});
    let chave = cache::chave(&rel, &params);
    if !refresh && let Some(leitura) = cache::ler::<T>(root, coletor, &chave) {
        let aviso_stale = if leitura.frescor.is_fresh() {
            None
        } else {
            Some(cache::aviso_stale(coletor, leitura.idade))
        };
        return Ok(cache::DadoLento {
            dados: refiltrar(leitura.dados, &cfg.general.exclude),
            aviso_stale,
        });
    }
    let inicio = std::time::Instant::now();
    let head = cache::head_atual(root);
    let worktree = cache::worktree_atual(root);
    let dados = rodar(root, pacote, cfg)?;
    if let Err(e) = cache::gravar(
        root,
        coletor,
        &chave,
        &params,
        &head,
        &worktree,
        inicio.elapsed().as_millis() as u64,
        &dados,
    ) {
        tracing::warn!("cache do {coletor} não gravado: {e:#}");
    }
    Ok(cache::DadoLento {
        dados,
        aviso_stale: None,
    })
}

/// Roda `metrics analyze <scan> --reporter=json --json-path=<tmp>` e devolve
/// o conteúdo do arquivo JSON.
fn correr_metricas(
    _root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    como: DclComo,
) -> Result<String, CollectError> {
    let tmp = tempfile::tempdir().map_err(|e| {
        CollectError::Unavailable(format!("dart_code_linter não disponível (sem tmp: {e})"))
    })?;
    let json_path = tmp.path().join("metrics.json");
    let mut args = base_args(como, "analyze");
    args.push(scan_dir(pacote));
    args.push("--reporter=json".to_string());
    args.push(format!("--json-path={}", json_path.display()));
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let saida = correr_dcl(dart_bin, &args_ref, pacote, cfg)?;
    // Exit 0 ou 1 trazem o arquivo; outro código = falha de verdade.
    match saida.status {
        Some(0) | Some(1) => std::fs::read_to_string(&json_path).map_err(|e| {
            CollectError::Unavailable(format!(
                "dart_code_linter não disponível (sem relatório: {e})"
            ))
        }),
        _ => Err(falha(saida)),
    }
}

/// Roda `check-unused-files` ou `check-unused-code` e devolve o stdout.
fn correr_unused(
    _root: &Root,
    pacote: &Path,
    cfg: &Config,
    dart_bin: &str,
    como: DclComo,
    sub: &str,
) -> Result<String, CollectError> {
    let mut args = base_args(como, sub);
    args.push(scan_dir(pacote));
    args.push("--reporter=json".to_string());
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let saida = correr_dcl(dart_bin, &args_ref, pacote, cfg)?;
    match saida.status {
        // 0 = limpo, 1 = achou problemas (JSON normal nos dois).
        Some(0) | Some(1) => Ok(saida.stdout),
        _ => Err(falha(saida)),
    }
}

fn correr_dcl(
    dart_bin: &str,
    args: &[&str],
    pacote: &Path,
    cfg: &Config,
) -> Result<crate::runner::ToolOutput, CollectError> {
    let timeout = Duration::from_secs(cfg.general.timeout_secs);
    let saida = runner::run_tool(dart_bin, args, pacote, timeout, &[]).map_err(|e| match e {
        runner::ToolError::NotInstalled(_) => {
            CollectError::Unavailable(format!("dart não disponível (não instalado: {dart_bin})"))
        }
        runner::ToolError::Timeout(d) => CollectError::Unavailable(format!(
            "dart_code_linter não disponível (tempo esgotado após {d:?})"
        )),
        runner::ToolError::Io(e) => CollectError::Unavailable(format!(
            "dart_code_linter não disponível (erro de E/S: {e})"
        )),
    })?;
    let junta = format!("{}\n{}", saida.stdout, saida.stderr);
    // Sem o global ativado (e sem dev_dependency): o `dart pub global run`
    // real avisa com saída 0 — vira a mensagem do passo, não erro.
    if junta.contains("No active package") {
        return Err(CollectError::Unavailable(indisponivel_msg().to_string()));
    }
    Ok(saida)
}

fn falha(saida: crate::runner::ToolOutput) -> CollectError {
    let detalhe: String = saida
        .stderr
        .trim()
        .chars()
        .take(200)
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    tracing::warn!("dart_code_linter falhou ({:?}): {detalhe}", saida.status);
    CollectError::Unavailable(format!(
        "dart_code_linter não disponível (falhou: {detalhe})"
    ))
}

/// `dart run dart_code_linter:metrics …` ou o global equivalente.
fn base_args(como: DclComo, sub: &str) -> Vec<String> {
    let mut args = match como {
        DclComo::DartRun => vec!["run".to_string(), "dart_code_linter:metrics".to_string()],
        DclComo::Global => vec![
            "pub".to_string(),
            "global".to_string(),
            "run".to_string(),
            "dart_code_linter:metrics".to_string(),
        ],
    };
    args.push(sub.to_string());
    args
}

/// O que escanear: `lib` se existe, senão o pacote inteiro.
fn scan_dir(pacote: &Path) -> String {
    if pacote.join("lib").is_dir() {
        "lib".to_string()
    } else {
        ".".to_string()
    }
}

/// Extrai o JSON do stdout misturado ao spinner: do primeiro `{` ao último
/// `}` (forma do P01).
fn extrai_json(stdout: &str) -> Option<&str> {
    let inicio = stdout.find('{')?;
    let fim = stdout.rfind('}')?;
    if fim < inicio {
        return None;
    }
    Some(&stdout[inicio..=fim])
}

/// Converte o `analyze` em métricas por função.
///
/// Ordem: complexidade desc, linhas desc, caminho, linha, nome.
pub fn parse_metricas(
    json: &str,
    pacote_rel: &str,
    exclude: &[String],
) -> Result<Vec<FnMetric>, CollectError> {
    let bruto = extrai_json(json).unwrap_or(json);
    let saida: MetricsJson = serde_json::from_str(bruto).map_err(|e| {
        let trecho: String = bruto.chars().take(200).collect();
        tracing::warn!("dart_code_linter devolveu JSON inválido ({e}): {trecho}");
        CollectError::Unavailable(format!(
            "dart_code_linter não disponível (saída inesperada: {e})"
        ))
    })?;
    let mut funcoes = Vec::new();
    for registro in &saida.records {
        for (nome, funcao) in &registro.functions {
            let metricas: std::collections::HashMap<&str, f64> = funcao
                .metrics
                .iter()
                .map(|m| (m.id.as_str(), m.value))
                .collect();
            let caminho = compor(pacote_rel, &registro.path);
            if exclude::excluido_por(&caminho, exclude) {
                continue;
            }
            funcoes.push(FnMetric {
                path: caminho,
                line: funcao.code_span.start.line,
                name: nome.clone(),
                cyclomatic: metrica(&metricas, "cyclomatic-complexity"),
                nesting: metrica(&metricas, "maximum-nesting-level"),
                params: metrica(&metricas, "number-of-parameters"),
                lines: metrica(&metricas, "lines-of-code"),
            });
        }
    }
    funcoes.sort_by(|a, b| {
        b.cyclomatic
            .cmp(&a.cyclomatic)
            .then(b.lines.cmp(&a.lines))
            .then(a.path.cmp(&b.path))
            .then(a.line.cmp(&b.line))
            .then(a.name.cmp(&b.name))
    });
    Ok(funcoes)
}

fn metrica(metricas: &std::collections::HashMap<&str, f64>, id: &str) -> u32 {
    metricas.get(id).copied().unwrap_or(0.0).max(0.0) as u32
}

/// Converte o `check-unused-files` em caminhos ordenados.
pub fn parse_unused_files(
    stdout: &str,
    pacote_rel: &str,
    exclude: &[String],
) -> Result<Vec<String>, CollectError> {
    let bruto = extrai_json(stdout).ok_or_else(|| {
        CollectError::Unavailable(
            "dart_code_linter não disponível (saída inesperada do check-unused-files)".to_string(),
        )
    })?;
    let saida: UnusedFilesJson = serde_json::from_str(bruto).map_err(|e| {
        CollectError::Unavailable(format!(
            "dart_code_linter não disponível (saída inesperada: {e})"
        ))
    })?;
    let mut arquivos: Vec<String> = saida
        .unused_files
        .iter()
        .map(|f| compor(pacote_rel, &f.path))
        .filter(|p| !exclude::excluido_por(p, exclude))
        .collect();
    arquivos.sort();
    arquivos.dedup();
    Ok(arquivos)
}

/// Converte o `check-unused-code` em membros ordenados.
pub fn parse_unused_code(
    stdout: &str,
    pacote_rel: &str,
    exclude: &[String],
) -> Result<Vec<DartUnusedMember>, CollectError> {
    let bruto = extrai_json(stdout).ok_or_else(|| {
        CollectError::Unavailable(
            "dart_code_linter não disponível (saída inesperada do check-unused-code)".to_string(),
        )
    })?;
    let saida: UnusedCodeJson = serde_json::from_str(bruto).map_err(|e| {
        CollectError::Unavailable(format!(
            "dart_code_linter não disponível (saída inesperada: {e})"
        ))
    })?;
    let mut membros = Vec::new();
    for arquivo in &saida.unused_code {
        for problema in &arquivo.issues {
            let caminho = compor(pacote_rel, &arquivo.path);
            if exclude::excluido_por(&caminho, exclude) {
                continue;
            }
            membros.push(DartUnusedMember {
                path: caminho,
                line: problema.line,
                name: problema.declaration_name.clone(),
                kind: problema.declaration_type.clone(),
            });
        }
    }
    membros.sort_by(|a, b| {
        (a.path.clone(), a.line, a.kind.clone(), a.name.clone()).cmp(&(
            b.path.clone(),
            b.line,
            b.kind.clone(),
            b.name.clone(),
        ))
    });
    Ok(membros)
}

fn compor(pacote_rel: &str, rel: &str) -> String {
    let rel = rel.replace('\\', "/");
    let rel = rel.strip_prefix("./").unwrap_or(&rel);
    if pacote_rel.is_empty() {
        rel.to_string()
    } else {
        format!("{pacote_rel}/{rel}")
    }
}

// --- Formatos reais do dart_code_linter 4.4.x (amostras P01) ---

#[derive(Debug, Deserialize)]
struct MetricsJson {
    #[serde(default)]
    records: Vec<MetricsRecord>,
}

#[derive(Debug, Deserialize)]
struct MetricsRecord {
    #[serde(default)]
    path: String,
    #[serde(default)]
    functions: std::collections::HashMap<String, MetricsFunction>,
}

#[derive(Debug, Deserialize)]
struct MetricsFunction {
    #[serde(rename = "codeSpan")]
    code_span: MetricsSpan,
    #[serde(default)]
    metrics: Vec<MetricsValue>,
}

#[derive(Debug, Deserialize)]
struct MetricsSpan {
    #[serde(default)]
    start: MetricsPos,
}

#[derive(Debug, Deserialize, Default)]
struct MetricsPos {
    #[serde(default)]
    line: u32,
}

#[derive(Debug, Deserialize)]
struct MetricsValue {
    #[serde(rename = "metricsId")]
    id: String,
    #[serde(default)]
    value: f64,
}

#[derive(Debug, Deserialize)]
struct UnusedFilesJson {
    #[serde(rename = "unusedFiles", default)]
    unused_files: Vec<UnusedFile>,
}

#[derive(Debug, Deserialize)]
struct UnusedFile {
    #[serde(default)]
    path: String,
}

#[derive(Debug, Deserialize)]
struct UnusedCodeJson {
    #[serde(rename = "unusedCode", default)]
    unused_code: Vec<UnusedCodeFile>,
}

#[derive(Debug, Deserialize)]
struct UnusedCodeFile {
    #[serde(default)]
    path: String,
    #[serde(default)]
    issues: Vec<UnusedIssue>,
}

#[derive(Debug, Deserialize)]
struct UnusedIssue {
    #[serde(rename = "declarationType", default)]
    declaration_type: String,
    #[serde(rename = "declarationName", default)]
    declaration_name: String,
    #[serde(default)]
    line: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metricas_da_amostra() {
        let texto = std::fs::read_to_string("tests/fixtures/outputs/dcl-metrics.json").unwrap();
        let funcoes = parse_metricas(&texto, "", &[]).unwrap();
        // 25 funções em 3 records (contado com `python3`: soma de
        // `len(r['functions'])` sobre `records` da amostra P01).
        assert_eq!(funcoes.len(), 25, "{funcoes:?}");
        // Ordenado por complexidade desc.
        assert!(
            funcoes
                .windows(2)
                .all(|w| w[0].cyclomatic >= w[1].cyclomatic),
            "{funcoes:?}"
        );
        assert!(
            funcoes
                .iter()
                .any(|f| f.name.contains("createAudioRecordingService")),
            "{funcoes:?}"
        );
    }

    #[test]
    fn unused_files_da_amostra() {
        let texto =
            std::fs::read_to_string("tests/fixtures/outputs/dcl-unused-files.json").unwrap();
        let arquivos = parse_unused_files(&texto, "lib", &[]).unwrap();
        assert!(!arquivos.is_empty());
        assert!(
            arquivos
                .iter()
                .all(|a| a.starts_with("lib/") && a.ends_with(".dart")),
            "{arquivos:?}"
        );
        let mut ordenados = arquivos.clone();
        ordenados.sort();
        assert_eq!(arquivos, ordenados, "fora de ordem");
    }

    #[test]
    fn unused_code_da_amostra() {
        let texto = std::fs::read_to_string("tests/fixtures/outputs/dcl-unused-code.json").unwrap();
        let membros = parse_unused_code(&texto, "", &[]).unwrap();
        assert!(!membros.is_empty());
        let primeiro = &membros[0];
        assert!(!primeiro.name.is_empty() && !primeiro.kind.is_empty());
        // O exemplo da P01: variável de nível superior com linha.
        assert!(
            membros.iter().any(|m| m.name == "audioRecordingSupported"
                && m.kind == "top level variable"
                && m.line == 26),
            "{membros:?}"
        );
    }

    #[test]
    fn extrai_json_ignora_spinner() {
        let saida = "\u{1b}[2K⠙ Checking...\u{1b}[2K\n{\"a\": 1}\n";
        assert_eq!(extrai_json(saida), Some("{\"a\": 1}"));
        assert_eq!(extrai_json("sem json"), None);
    }

    /// Finge o global ausente: um `dart` falso que imprime `No active
    /// package` (como o `dart pub global run` real faz, com saída 0).
    #[test]
    #[cfg(unix)]
    fn global_ausente_da_mensagem_do_passo() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let falso = tmp.path().join("dart");
        std::fs::write(
            &falso,
            "#!/bin/sh\necho 'No active package dart_code_linter.'\n",
        )
        .unwrap();
        std::fs::set_permissions(&falso, std::fs::Permissions::from_mode(0o755)).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let cfg = Config::default();
        std::fs::write(dir.path().join("pubspec.yaml"), "name: x\n").unwrap();
        let erro = arquivos_lento(
            &root,
            dir.path(),
            &cfg,
            falso.to_str().unwrap(),
            DclComo::Global,
            true,
        )
        .unwrap_err();
        assert_eq!(format!("{erro}"), indisponivel_msg());
    }

    #[test]
    fn sem_dart_nem_global() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::new(dir.path());
        let cfg = Config::default();
        std::fs::write(dir.path().join("pubspec.yaml"), "name: x\n").unwrap();
        let erro = arquivos_lento(
            &root,
            dir.path(),
            &cfg,
            "code-health-programa-que-nao-existe-xyz",
            DclComo::Global,
            true,
        )
        .unwrap_err();
        assert!(format!("{erro}").contains("não instalado"), "{erro}");
    }
}
