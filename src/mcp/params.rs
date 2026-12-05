use schemars::JsonSchema;
use serde::Deserialize;

/// Parâmetros que toda tool aceita.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct Common {
    /// Caminho relativo à raiz do repositório. Padrão: a raiz.
    pub path: Option<String>,
    /// Quantos itens por lista. Padrão: 10 (config general.top_n).
    pub top_n: Option<usize>,
}

/// Parâmetros da tool `ping`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PingParams {
    #[serde(flatten)]
    pub common: Common,
}

/// Parâmetros da tool `health_summary`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct HealthSummaryParams {
    #[serde(flatten)]
    pub common: Common,
}

/// Parâmetros da tool `duplicates_literal`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct DuplicatesLiteralParams {
    #[serde(flatten)]
    pub common: Common,
    /// Mínimo de tokens para contar como duplicação (padrão: jscpd.min_tokens).
    pub min_tokens: Option<u32>,
    /// Filtra pares pelo formato do jscpd (ex.: `dart`, `rust`).
    pub lang: Option<String>,
}

/// Parâmetros da tool `dead_code`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct DeadCodeParams {
    #[serde(flatten)]
    pub common: Common,
    /// `true` roda os coletores de novo e regrava o cache; senão, usa o
    /// cache mesmo `Stale` (com aviso de idade).
    pub refresh: Option<bool>,
}

/// Parâmetros da tool `lint_summary`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct LintSummaryParams {
    #[serde(flatten)]
    pub common: Common,
    /// `true` roda os coletores de novo e regrava o cache; senão, usa o
    /// cache mesmo `Stale` (com aviso de idade).
    pub refresh: Option<bool>,
    /// Filtra por coletor: `"clippy"` ou `"dart"`.
    pub tool: Option<String>,
}

/// Parâmetros da tool `snapshot`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SnapshotParams {
    /// Rótulo do snapshot (ex.: `"antes da refatoração"`).
    pub label: Option<String>,
    /// `true` (padrão) roda os coletores lentos de novo e regrava o cache;
    /// `false` usa o cache mesmo `Stale` (com aviso de idade).
    pub refresh: Option<bool>,
}

/// Parâmetros da tool `trend`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TrendParams {
    /// Métrica (ex.: `code`, `dup_pct`, `lints`).
    pub metric: String,
    /// Escopo: `repo` (padrão), `lang`, `package` ou `file`.
    pub scope: Option<String>,
    /// Nome dentro do escopo (ex.: `Rust`, `mini`, `src/a.rs`).
    pub scope_name: Option<String>,
    /// Quantos snapshots (padrão: 10).
    pub last_n: Option<usize>,
}
/// Parâmetros da tool `hotspots`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct HotspotsParams {
    #[serde(flatten)]
    pub common: Common,
    /// Janela de churn: `90d`, `12w`, `6m`, `1y` (padrão: hotspots.since).
    pub since: Option<String>,
    /// Filtra por linguagem do scc (ex.: `dart`, `rust`).
    pub lang: Option<String>,
}
/// Parâmetros da tool `largest_units`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct LargestUnitsParams {
    #[serde(flatten)]
    pub common: Common,
    /// O que ranquear: `file` (único suportado no P04) ou `function` (P10).
    pub kind: Option<String>,
    /// Filtra por linguagem do scc (ex.: `dart`, `rust`).
    pub lang: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O passo P03 manda confirmar que o schemars achata o `flatten`:
    /// `path` e `top_n` têm de sair como propriedades diretas (é o que o
    /// Claude lê no `inputSchema`), não dentro de `allOf`.
    #[test]
    fn flatten_vira_propriedades_diretas() {
        let schema = schemars::schema_for!(PingParams);
        let json = serde_json::to_value(&schema).unwrap();
        let props = json
            .get("properties")
            .unwrap_or_else(|| panic!("sem properties: {json}"));
        assert!(props.get("path").is_some(), "sem path: {json}");
        assert!(props.get("top_n").is_some(), "sem top_n: {json}");
    }

    #[test]
    fn hotspots_tem_since_e_lang() {
        let json = serde_json::to_value(schemars::schema_for!(HotspotsParams)).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["path", "top_n", "since", "lang"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
    }

    #[test]
    fn largest_units_tem_kind_e_lang() {
        let schema = schemars::schema_for!(LargestUnitsParams);
        let json = serde_json::to_value(&schema).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["path", "top_n", "kind", "lang"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
    }

    #[test]
    fn duplicates_literal_tem_min_tokens_e_lang() {
        let schema = schemars::schema_for!(DuplicatesLiteralParams);
        let json = serde_json::to_value(&schema).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["path", "top_n", "min_tokens", "lang"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
    }

    #[test]
    fn dead_code_e_lint_summary_tem_refresh() {
        for schema in [
            schemars::schema_for!(DeadCodeParams),
            schemars::schema_for!(LintSummaryParams),
        ] {
            let json = serde_json::to_value(&schema).unwrap();
            let props = json.get("properties").expect("sem properties");
            for campo in ["path", "top_n", "refresh"] {
                assert!(props.get(campo).is_some(), "sem {campo}: {json}");
            }
        }
        let json = serde_json::to_value(schemars::schema_for!(LintSummaryParams)).unwrap();
        let props = json.get("properties").expect("sem properties");
        assert!(props.get("tool").is_some(), "sem tool: {json}");
    }

    #[test]
    fn snapshot_e_trend_tem_campos() {
        let json = serde_json::to_value(schemars::schema_for!(SnapshotParams)).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["label", "refresh"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
        let json = serde_json::to_value(schemars::schema_for!(TrendParams)).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["metric", "scope", "scope_name", "last_n"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
    }
}
