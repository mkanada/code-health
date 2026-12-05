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
}
