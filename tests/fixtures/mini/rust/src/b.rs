/// Cópia literal de `parse_pairs` com outro nome (duplicação literal, P05).
pub fn parse_pairs_copia(texto: &str) -> Vec<(String, String)> {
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

/// Soma pares com laço (duplicação semântica com `c.rs`, P13).
pub fn sum_even(valores: &[i32]) -> i32 {
    let mut total = 0;
    for v in valores {
        if *v % 2 == 0 {
            total += *v;
        }
    }
    total
}
