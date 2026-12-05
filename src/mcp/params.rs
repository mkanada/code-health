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
    fn largest_units_tem_kind_e_lang() {
        let schema = schemars::schema_for!(LargestUnitsParams);
        let json = serde_json::to_value(&schema).unwrap();
        let props = json.get("properties").expect("sem properties");
        for campo in ["path", "top_n", "kind", "lang"] {
            assert!(props.get(campo).is_some(), "sem {campo}: {json}");
        }
    }
}
