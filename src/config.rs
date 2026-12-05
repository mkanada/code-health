use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// Configuração lida de `<raiz>/code-health.toml` (ou padrões).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub general: General,
    #[serde(default)]
    pub limits: Limits,
    #[serde(default)]
    pub jscpd: Jscpd,
    #[serde(default)]
    pub hotspots: Hotspots,
    #[serde(default)]
    pub semantic: Semantic,
}

#[derive(Debug, Clone, Deserialize)]
pub struct General {
    #[serde(default = "padrao_top_n")]
    pub top_n: usize,
    #[serde(default = "padrao_timeout")]
    pub timeout_secs: u64,
    #[serde(default = "padrao_exclude")]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Limits {
    #[serde(default = "limite_crescimento")]
    pub total_growth_pct: f64,
    #[serde(default = "limite_arquivo_novo")]
    pub new_file_lines: usize,
    #[serde(default = "limite_funcao_nova")]
    pub new_function_lines: usize,
    #[serde(default = "limite_dup")]
    pub literal_dup_increase_pts: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Jscpd {
    #[serde(default = "jscpd_min_tokens")]
    pub min_tokens: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hotspots {
    #[serde(default = "hotspots_since")]
    pub since: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Semantic {
    #[serde(default = "verdadeiro")]
    pub enabled: bool,
    #[serde(default = "ollama_url_padrao")]
    pub ollama_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default = "lote_padrao")]
    pub batch_size: usize,
    #[serde(default = "nos_funcao")]
    pub min_nodes_function: usize,
    #[serde(default = "nos_bloco")]
    pub min_nodes_block: usize,
    #[serde(default = "limiar_padrao")]
    pub threshold_rust: f64,
    #[serde(default = "limiar_padrao")]
    pub threshold_dart: f64,
    #[serde(default = "nomes_excluidos")]
    pub excluded_names: Vec<String>,
    #[serde(default = "verdadeiro")]
    pub skip_tests: bool,
}

fn padrao_top_n() -> usize {
    10
}
fn padrao_timeout() -> u64 {
    300
}
fn padrao_exclude() -> Vec<String> {
    [
        "build/",
        "target/",
        ".dart_tool/",
        "*.g.dart",
        "*.freezed.dart",
        "*.mocks.dart",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}
fn limite_crescimento() -> f64 {
    10.0
}
fn limite_arquivo_novo() -> usize {
    500
}
fn limite_funcao_nova() -> usize {
    80
}
fn limite_dup() -> f64 {
    1.0
}
fn jscpd_min_tokens() -> usize {
    50
}
fn hotspots_since() -> String {
    "90d".to_string()
}
fn verdadeiro() -> bool {
    true
}
fn ollama_url_padrao() -> String {
    "http://localhost:11434".to_string()
}
fn lote_padrao() -> usize {
    32
}
fn nos_funcao() -> usize {
    40
}
fn nos_bloco() -> usize {
    60
}
fn limiar_padrao() -> f64 {
    0.92
}
fn nomes_excluidos() -> Vec<String> {
    [
        "build",
        "copyWith",
        "toJson",
        "fromJson",
        "==",
        "hashCode",
        "props",
        "toString",
        "createState",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

impl Default for General {
    fn default() -> Self {
        Self {
            top_n: padrao_top_n(),
            timeout_secs: padrao_timeout(),
            exclude: padrao_exclude(),
        }
    }
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            total_growth_pct: limite_crescimento(),
            new_file_lines: limite_arquivo_novo(),
            new_function_lines: limite_funcao_nova(),
            literal_dup_increase_pts: limite_dup(),
        }
    }
}
impl Default for Jscpd {
    fn default() -> Self {
        Self {
            min_tokens: jscpd_min_tokens(),
        }
    }
}
impl Default for Hotspots {
    fn default() -> Self {
        Self {
            since: hotspots_since(),
        }
    }
}
impl Default for Semantic {
    fn default() -> Self {
        Self {
            enabled: true,
            ollama_url: ollama_url_padrao(),
            model: String::new(),
            batch_size: lote_padrao(),
            min_nodes_function: nos_funcao(),
            min_nodes_block: nos_bloco(),
            threshold_rust: limiar_padrao(),
            threshold_dart: limiar_padrao(),
            excluded_names: nomes_excluidos(),
            skip_tests: true,
        }
    }
}
impl Config {
    /// Lê `<raiz>/code-health.toml` se existir; senão, padrões.
    /// Devolve `(config, avisos)`; campo desconhecido gera aviso, não erro.
    pub fn load(raiz: &Path) -> (Self, Vec<String>) {
        let caminho = raiz.join("code-health.toml");
        let texto = match std::fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), vec![]),
            Err(e) => {
                let msg = format!("{}: {e}", caminho.display());
                return (Self::default(), vec![format!("não foi possível ler {msg}")]);
            }
        };
        match Self::parse(&texto, &caminho) {
            Ok(v) => v,
            Err(e) => (Self::default(), vec![format!("{e:#}")] as Vec<String>),
        }
    }

    fn parse(texto: &str, caminho: &Path) -> Result<(Self, Vec<String>)> {
        let valor: toml::Value = toml::from_str(texto)
            .with_context(|| format!("TOML inválido em {}", caminho.display()))?;
        let mut avisos = Vec::new();
        if let Some(tabela) = valor.as_table() {
            const TOPO: &[&str] = &["general", "limits", "jscpd", "hotspots", "semantic"];
            for chave in tabela.keys() {
                if !TOPO.contains(&chave.as_str()) {
                    avisos.push(format!("campo desconhecido: {chave}"));
                }
            }
            avisa_desconhecidas(
                &mut avisos,
                tabela,
                "general",
                &["top_n", "timeout_secs", "exclude"],
            );
            avisa_desconhecidas(
                &mut avisos,
                tabela,
                "limits",
                &[
                    "total_growth_pct",
                    "new_file_lines",
                    "new_function_lines",
                    "literal_dup_increase_pts",
                ],
            );
            avisa_desconhecidas(&mut avisos, tabela, "jscpd", &["min_tokens"]);
            avisa_desconhecidas(&mut avisos, tabela, "hotspots", &["since"]);
            avisa_desconhecidas(
                &mut avisos,
                tabela,
                "semantic",
                &[
                    "enabled",
                    "ollama_url",
                    "model",
                    "batch_size",
                    "min_nodes_function",
                    "min_nodes_block",
                    "threshold_rust",
                    "threshold_dart",
                    "excluded_names",
                    "skip_tests",
                ],
            );
        }
        let cfg: Self = valor
            .try_into()
            .with_context(|| format!("configuração inválida em {}", caminho.display()))?;
        Ok((cfg, avisos))
    }

    /// Variante que propaga erro (usada nos testes de TOML inválido).
    pub fn load_strict(raiz: &Path) -> Result<(Self, Vec<String>)> {
        let caminho = raiz.join("code-health.toml");
        let texto = std::fs::read_to_string(&caminho)
            .with_context(|| format!("não foi possível ler {}", caminho.display()))?;
        Self::parse(&texto, &caminho)
    }
}

fn avisa_desconhecidas(
    avisos: &mut Vec<String>,
    tabela: &toml::map::Map<String, toml::Value>,
    secao: &str,
    conhecidas: &[&str],
) {
    if let Some(toml::Value::Table(sub)) = tabela.get(secao) {
        for chave in sub.keys() {
            if !conhecidas.contains(&chave.as_str()) {
                avisos.push(format!("campo desconhecido: {secao}.{chave}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padroes_sem_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let (cfg, avisos) = Config::load(dir.path());
        assert!(avisos.is_empty());
        assert_eq!(cfg.general.top_n, 10);
        assert_eq!(cfg.general.timeout_secs, 300);
        assert_eq!(cfg.limits.total_growth_pct, 10.0);
        assert_eq!(cfg.jscpd.min_tokens, 50);
        assert_eq!(cfg.hotspots.since, "90d");
        assert!(cfg.semantic.enabled);
        assert_eq!(cfg.semantic.ollama_url, "http://localhost:11434");
        assert_eq!(cfg.semantic.model, "");
        assert_eq!(cfg.semantic.batch_size, 32);
    }

    #[test]
    fn parcial_mistura_com_padroes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("code-health.toml"),
            "[general]\ntop_n = 5\n",
        )
        .unwrap();
        let (cfg, avisos) = Config::load(dir.path());
        assert!(avisos.is_empty());
        assert_eq!(cfg.general.top_n, 5);
        assert_eq!(cfg.general.timeout_secs, 300);
    }

    #[test]
    fn desconhecida_gere_aviso_sem_erro() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("code-health.toml"),
            "[general]\ntop_n = 7\nestranho = 1\n[esquisito]\nx = 1\n",
        )
        .unwrap();
        let (cfg, avisos) = Config::load(dir.path());
        assert_eq!(cfg.general.top_n, 7);
        assert!(avisos.iter().any(|a| a.contains("general.estranho")));
        assert!(avisos.iter().any(|a| a.contains("esquisito")));
    }

    #[test]
    fn toml_invalido_gera_erro_com_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("code-health.toml"), "[general\n").unwrap();
        let erro = Config::load_strict(dir.path()).unwrap_err();
        let msg = format!("{erro:#}");
        assert!(
            msg.contains("code-health.toml"),
            "erro sem nome do arquivo: {msg}"
        );
    }
}
