/// Tradução de `general.exclude` para as flags de cada coletor.
///
/// Os passos P04 (`scc`) e P05 (`jscpd`) partem da mesma lista, mas cada
/// ferramenta tem sua sintaxe: o `scc` aceita `--exclude-dir` e regex
/// (`--not-match`), o `jscpd` aceita globs no `--ignore`. O que nenhuma flag
/// pega, o `parse` de cada coletor refiltra com [`excluido_por`] (rede de
/// segurança, mesmo comportamento do P04).
pub fn excluido_por(rel: &str, exclude: &[String]) -> bool {
    exclude.iter().any(|p| casa_padrao(rel, p))
}

fn casa_padrao(rel: &str, padrao: &str) -> bool {
    if let Some(dir) = padrao.strip_suffix('/') {
        return rel == dir || rel.starts_with(&format!("{dir}/"));
    }
    if !padrao.contains('/') {
        // Sem barra: casa contra o nome base (ex.: `*.g.dart`).
        let base = rel.rsplit('/').next().unwrap_or(rel);
        return casa_glob(base, padrao);
    }
    casa_glob(rel, padrao)
}

/// Glob simples (`*`, `?`) para filtrar no `parse`.
fn casa_glob(texto: &str, padrao: &str) -> bool {
    let t: Vec<char> = texto.chars().collect();
    let p: Vec<char> = padrao.chars().collect();
    casa_glob_rec(&t, &p)
}

fn casa_glob_rec(t: &[char], p: &[char]) -> bool {
    if p.is_empty() {
        return t.is_empty();
    }
    if p[0] == '*' {
        // `*` casa com zero ou mais chars (inclui `/`, como no gitignore simples).
        for i in 0..=t.len() {
            if casa_glob_rec(&t[i..], &p[1..]) {
                return true;
            }
        }
        return false;
    }
    if t.is_empty() {
        return false;
    }
    if p[0] == '?' || p[0] == t[0] {
        return casa_glob_rec(&t[1..], &p[1..]);
    }
    false
}

/// Traduz um padrão de `general.exclude` para o glob do `jscpd --ignore`.
///
/// Medido no P05 (jscpd 5.4.3): `build/` puro **não** exclui; o que exclui é
/// `**/build/**`. Regras: `dir/` vira `**/dir/**`; sem `/` vira `**/<glob>`;
/// com `/` no meio vira as duas formas (`**/<p>` para o arquivo e
/// `**/<p>/**` para o conteúdo do dir).
pub fn glob_para_jscpd(padrao: &str) -> Vec<String> {
    if let Some(dir) = padrao.strip_suffix('/') {
        if dir.contains(['*', '?', '[']) || dir.contains('/') {
            return vec![format!("**/{padrao}"), format!("**/{padrao}**")];
        }
        return vec![format!("**/{dir}/**")];
    }
    if !padrao.contains('/') {
        return vec![format!("**/{padrao}")];
    }
    vec![format!("**/{padrao}"), format!("**/{padrao}/**")]
}

/// Junta todos os padrões traduzidos num único `--ignore` (vírgula separa).
pub fn ignore_para_jscpd(exclude: &[String]) -> Option<String> {
    let mut globs = Vec::new();
    for padrao in exclude {
        globs.extend(glob_para_jscpd(padrao));
    }
    // `.code-health/` (cache do P05) nunca entra no escaneamento.
    globs.push("**/.code-health/**".to_string());
    Some(globs.join(","))
}

/// Traduz um glob de `general.exclude` para a regex do `scc --not-match`.
pub fn glob_para_regex(padrao: &str) -> String {
    let sem_barra = padrao.strip_suffix('/').unwrap_or(padrao);
    let mut re = String::new();
    for c in sem_barra.chars() {
        match c {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            '.' | '+' | '(' | ')' | '|' | '^' | '$' | '{' | '}' | '[' | ']' | '\\' => {
                re.push('\\');
                re.push(c);
            }
            outro => re.push(outro),
        }
    }
    re
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dir_barra_casa_prefixo() {
        assert!(excluido_por("build/saida.dart", &["build/".to_string()]));
        assert!(!excluido_por("lib/build.dart", &["build/".to_string()]));
    }

    #[test]
    fn glob_sem_barra_casa_basename() {
        let excl = ["*.g.dart".to_string()];
        assert!(excluido_por("lib/a.g.dart", &excl));
        assert!(!excluido_por("lib/a.dart", &excl));
    }

    #[test]
    fn jscpd_dir_simples_vira_glob_duplo_asterisco() {
        assert_eq!(glob_para_jscpd("build/"), vec!["**/build/**"]);
        assert_eq!(glob_para_jscpd("*.g.dart"), vec!["**/*.g.dart"]);
    }

    #[test]
    fn jscpd_com_barra_no_meio_vira_as_duas_formas() {
        assert_eq!(
            glob_para_jscpd("tool/saida"),
            vec!["**/tool/saida", "**/tool/saida/**"]
        );
    }
}
