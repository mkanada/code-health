/// Converte pares "chave=valor" em tuplas (cerca de 30 linhas).
pub fn parse_pairs(texto: &str) -> Vec<(String, String)> {
    let mut saida = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        if linha.starts_with('#') {
            continue;
        }
        let partes: Vec<&str> = linha.splitn(2, '=').collect();
        if partes.len() != 2 {
            continue;
        }
        let chave = partes[0].trim().to_string();
        let valor = partes[1].trim().to_string();
        if chave.is_empty() {
            continue;
        }
        // Normaliza aspas simples em volta do valor.
        let valor = valor
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
            .unwrap_or(&valor)
            .to_string();
        saida.push((chave, valor));
    }
    saida
}
