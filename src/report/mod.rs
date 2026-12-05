/// Texto que uma tool devolve, montado em blocos com corte por orçamento.
///
/// Formato: linhas simples, sem tabelas Markdown (gastam tokens).
/// ```text
/// code-health · mini @ a1b2c3d
/// Maiores arquivos:
/// 1. src/a.rs  30
/// Avisos:
/// aviso: jscpd não disponível (não instalado)
/// ```
///
/// Números grandes saem com separador de milhar `.` (formato brasileiro);
/// use [`fmt_br`] para isso.
pub struct ToolText {
    cabecalho: String,
    secoes: Vec<Secao>,
    avisos: Vec<String>,
    erro: bool,
}

struct Secao {
    titulo: String,
    itens: Vec<String>,
}

impl ToolText {
    /// Texto de sucesso com o cabeçalho dado.
    pub fn new(cabecalho: impl Into<String>) -> Self {
        Self {
            cabecalho: cabecalho.into(),
            secoes: Vec::new(),
            avisos: Vec::new(),
            erro: false,
        }
    }

    /// Texto de erro de tool (vira `is_error: true` no MCP).
    /// O `render` devolve a mensagem; `is_error` avisa o wrapper.
    pub fn error(mensagem: impl Into<String>) -> Self {
        Self {
            cabecalho: mensagem.into(),
            secoes: Vec::new(),
            avisos: Vec::new(),
            erro: true,
        }
    }

    /// Se é erro de tool (`is_error: true`).
    pub fn is_error(&self) -> bool {
        self.erro
    }

    /// Adiciona uma seção; o título sai com `:` e os itens numerados.
    /// O título vai sem dois-pontos (o `render` põe).
    pub fn push_section(&mut self, titulo: impl Into<String>, itens: Vec<String>) {
        self.secoes.push(Secao {
            titulo: titulo.into(),
            itens,
        });
    }

    /// Adiciona um aviso; o `render` prefixa com `aviso: `.
    pub fn push_warning(&mut self, mensagem: impl Into<String>) {
        self.avisos.push(mensagem.into());
    }

    /// Monta o texto final cabendo em `limit_tokens` (ver [`crate::budget`]).
    ///
    /// 1. Se tudo cabe, devolve tudo.
    /// 2. Senão, corta do fim de cada lista (a mais longa primeiro, item a
    ///    item, empate fica com a primeira seção) até caber; cada lista
    ///    cortada termina com `+N itens; peça top_n maior`.
    ///    Cabeçalho e avisos nunca são cortados.
    /// 3. Se nem o cabeçalho cabe (não deveria), corta no limite e termina
    ///    com `…`.
    pub fn render(&self, limit_tokens: usize) -> String {
        let mut cortes = vec![0usize; self.secoes.len()];
        loop {
            let texto = self.render_com_cortes(&cortes);
            if crate::budget::estimate_tokens(&texto) <= limit_tokens {
                return texto;
            }
            // A lista mais longa ainda com itens visíveis perde um do fim.
            let mut alvo: Option<usize> = None;
            for (i, secao) in self.secoes.iter().enumerate() {
                let visiveis = secao.itens.len() - cortes[i];
                if visiveis == 0 {
                    continue;
                }
                let mais_longa =
                    alvo.is_none_or(|a| visiveis > self.secoes[a].itens.len() - cortes[a]);
                if mais_longa {
                    alvo = Some(i);
                }
            }
            match alvo {
                Some(i) => cortes[i] += 1,
                // Nada mais a cortar e ainda não cabe: só cabeçalho+avisos
                // passam do limite; cai no corte bruto abaixo.
                None => break,
            }
        }
        let texto = self.render_com_cortes(&cortes);
        if crate::budget::estimate_tokens(&texto) <= limit_tokens {
            return texto;
        }
        // Bruto: cabe `limit_tokens * 3 - 1` chars mais o `…` final.
        let cabem = limit_tokens.saturating_mul(3).saturating_sub(1);
        let mut cortado: String = texto.chars().take(cabem).collect();
        cortado.push('…');
        cortado
    }

    fn render_com_cortes(&self, cortes: &[usize]) -> String {
        let mut linhas = vec![self.cabecalho.clone()];
        for (secao, cortados) in self
            .secoes
            .iter()
            .zip(cortes.iter().chain(std::iter::repeat(&0)))
        {
            linhas.push(format!("{}:", secao.titulo));
            let visiveis = secao.itens.len().saturating_sub(*cortados);
            for (i, item) in secao.itens.iter().take(visiveis).enumerate() {
                linhas.push(format!("{}. {item}", i + 1));
            }
            if *cortados > 0 {
                linhas.push(format!("+{cortados} itens; peça top_n maior"));
            }
        }
        if !self.avisos.is_empty() {
            linhas.push("Avisos:".to_string());
            for aviso in &self.avisos {
                linhas.push(format!("aviso: {aviso}"));
            }
        }
        linhas.join("\n")
    }
}

/// Formata inteiro com separador de milhar `.` (formato brasileiro).
pub fn fmt_br(n: u64) -> String {
    let digitos = n.to_string();
    let mut saida = String::with_capacity(digitos.len() + digitos.len() / 3);
    let resto = digitos.len() % 3;
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (i as isize - resto as isize) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabe_sozinho_volta_igual() {
        let texto = ToolText::new("code-health 0.1.0 · raiz mini · path .");
        assert_eq!(texto.render(1000), "code-health 0.1.0 · raiz mini · path .");
    }

    #[test]
    fn secoes_e_avisos_sem_corte() {
        let mut texto = ToolText::new("cab");
        texto.push_section("Lista", vec!["a".to_string(), "b".to_string()]);
        texto.push_warning("x quebrou (motivo)");
        assert_eq!(
            texto.render(1000),
            "cab\nLista:\n1. a\n2. b\nAvisos:\naviso: x quebrou (motivo)"
        );
    }

    #[test]
    fn erro_marca_flag() {
        let texto = ToolText::error("caminho fora do repositório: ../..");
        assert!(texto.is_error());
        assert_eq!(texto.render(1000), "caminho fora do repositório: ../..");
        let ok = ToolText::new("cab");
        assert!(!ok.is_error());
    }

    #[test]
    fn tres_listas_grandes_cortam_no_orcamento() {
        let mut texto = ToolText::new("code-health · mini");
        for s in 0..3 {
            let itens: Vec<String> = (0..200)
                .map(|i| format!("arquivo{s}/modulo{i}.rs  linhas {i}"))
                .collect();
            texto.push_section(format!("Seção {s}"), itens);
        }
        texto.push_warning("coletor x não disponível (não instalado)");
        let saida = texto.render(1000);
        assert!(
            crate::budget::estimate_tokens(&saida) <= 1000,
            "passou do orçamento: {}",
            crate::budget::estimate_tokens(&saida)
        );
        // Cada lista cortada termina com o marcador e o N certo.
        let mut por_secao: Vec<Vec<&str>> = vec![Vec::new()];
        for linha in saida.lines() {
            if linha.starts_with("Seção ") || linha == "Avisos:" {
                por_secao.push(Vec::new());
            }
            por_secao.last_mut().unwrap().push(linha);
        }
        for secao in por_secao.iter().skip(1).take(3) {
            let ultima = secao.last().unwrap();
            assert!(
                ultima.ends_with("itens; peça top_n maior"),
                "sem marcador: {ultima}"
            );
            let n: usize = ultima[1..].split(' ').next().unwrap().parse().unwrap();
            // N cortados + itens visíveis (tudo menos título e marcador) = 200.
            assert_eq!(n + secao.len() - 2, 200, "N errado em {ultima}");
        }
        // Avisos inteiros no fim.
        assert!(saida.ends_with("Avisos:\naviso: coletor x não disponível (não instalado)"));
    }

    #[test]
    fn cabecalho_gigante_corta_com_reticencia() {
        let texto = ToolText::new("x".repeat(100));
        let saida = texto.render(1);
        assert!(saida.ends_with('…'));
    }

    #[test]
    fn milhar_brasileiro() {
        assert_eq!(super::fmt_br(0), "0");
        assert_eq!(super::fmt_br(812), "812");
        assert_eq!(super::fmt_br(1842), "1.842");
        assert_eq!(super::fmt_br(98431), "98.431");
        assert_eq!(super::fmt_br(1234567), "1.234.567");
    }
}
