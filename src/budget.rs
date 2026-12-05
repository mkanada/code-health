/// Estima quantos tokens um texto ocupa: teto(chars / 3).
///
/// Estimativa conservadora para texto com código e acentos. Não usa
/// tokenizador de verdade; serve só para o orçamento das tools.
pub fn estimate_tokens(s: &str) -> usize {
    s.chars().count().div_ceil(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conta_basica() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abc"), 1);
        assert_eq!(estimate_tokens("abcd"), 2);
        assert_eq!(estimate_tokens("abcdef"), 2);
    }

    #[test]
    fn acentos_contam_por_char() {
        // 3 chars (ã é 1 char) → 1 token.
        assert_eq!(estimate_tokens("açã"), 1);
    }
}
