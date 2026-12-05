//! Calibração semântica: amostra estratificada e pontuação (P12).
//!
//! O `sample` calcula o produto escalar de todos os pares elegíveis da
//! linguagem, descarta os que o P13 também descartaria (unidade contida na
//! outra, faixas sobrepostas no mesmo arquivo, pares já cobertos pelo
//! jscpd) e sorteia `--pairs` pares estratificados por faixa de
//! similaridade, com semente fixa. O `score` lê o arquivo rotulado e sugere
//! o menor limiar com precisão ≥ 0,7.
//!
//! As funções puras (`candidatos`, `amostrar`, `renderizar`, `parse_rotulos`,
//! `pontuar`) não tocam em rede nem em binário externo: os testes usam
//! vetores sintéticos. O `cmd_sample`/`cmd_score` fazem o IO (banco, Ollama,
//! jscpd, arquivo).

use std::collections::HashMap;

use crate::collectors::jscpd::Faixa;
use crate::config::Config;
use crate::root::Root;
use crate::semantic::{Ollama, OllamaStatus, elegiveis, ensure_vectors};
use crate::store::{Store, UnidadeGravada};

/// Semente fixa do sorteio (gravada no arquivo; mesma semente, mesmo arquivo).
pub const SEED_CALIBRACAO: u64 = 2026_1205;

/// Faixas de similaridade, da mais alta à mais baixa: `[0,97; 1]`,
/// `[0,94; 0,97)`, `[0,90; 0,94)`, `[0,85; 0,90)`. Abaixo de 0,85 o par não
/// entra na amostra.
const FAIXAS: [(f32, &str); 4] = [
    (0.97, "[0,97; 1]"),
    (0.94, "[0,94; 0,97)"),
    (0.90, "[0,90; 0,94)"),
    (0.85, "[0,85; 0,90)"),
];

/// Similaridade mínima para entrar na amostra.
pub const SIM_MINIMA: f32 = 0.85;

/// Limiares do `score`: de 0,85 a 0,99 em passos de 0,01.
pub fn limiares() -> Vec<f32> {
    (85..=99).map(|t| t as f32 / 100.0).collect()
}

/// Um par candidato: índices nas unidades ordenadas + similaridade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Par {
    pub a: usize,
    pub b: usize,
    pub sim: f32,
}

/// Faixa de um valor de similaridade (0 a 3), ou `None` abaixo de 0,85.
pub fn faixa_de(sim: f32) -> Option<usize> {
    if !sim.is_finite() || sim < SIM_MINIMA {
        return None;
    }
    if sim >= FAIXAS[0].0 {
        Some(0)
    } else if sim >= FAIXAS[1].0 {
        Some(1)
    } else if sim >= FAIXAS[2].0 {
        Some(2)
    } else {
        Some(3)
    }
}

/// Produto escalar (os vetores do P11 têm norma 1, então vale como cosseno).
pub fn similaridade(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

/// Todos os pares com `sim >= 0,85`, já sem os que o P13 descartaria:
/// mesma unidade contida na outra, faixas sobrepostas no mesmo arquivo e
/// pares cobertos pelo jscpd (cada ponta sobrepõe um fragmento do mesmo
/// clone literal, em qualquer ordem).
///
/// `units` deve vir ordenada por `(path, start_line, hash)` (o `cmd_sample`
/// garante); os índices do `Par` apontam para ela.
pub fn candidatos(
    units: &[UnidadeGravada],
    vetores: &HashMap<String, Vec<f32>>,
    clones: &[(Faixa, Faixa)],
) -> Vec<Par> {
    use rayon::prelude::*;
    let mut pares: Vec<Par> = (0..units.len())
        .into_par_iter()
        .flat_map(|i| {
            let mut locais = Vec::new();
            let u = &units[i];
            let Some(va) = vetores.get(&u.hash) else {
                return locais;
            };
            for (v, j) in units.iter().skip(i + 1).zip(i + 1..) {
                // Só dentro da mesma linguagem (o P13 também não compara Rust
                // com Dart; o limiar calibrado vale por linguagem).
                if u.lang != v.lang {
                    continue;
                }
                let Some(vb) = vetores.get(&v.hash) else {
                    continue;
                };
                if va.len() != vb.len() {
                    continue;
                }
                let sim = similaridade(va, vb);
                if faixa_de(sim).is_none() {
                    continue;
                }
                if mesmo_arquivo_contido(u, v) || mesmo_arquivo_sobreposto(u, v) {
                    continue;
                }
                if coberto_pelo_jscpd(u, v, clones) {
                    continue;
                }
                locais.push(Par { a: i, b: j, sim });
            }
            locais
        })
        .collect();
    // Ordem determinística independente do número de threads.
    pares.sort_by(|p, q| {
        p.a.cmp(&q.a).then(p.b.cmp(&q.b)).then(
            p.sim
                .partial_cmp(&q.sim)
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    pares
}

/// Mesma `path` e uma faixa contém a outra (pai/filho do P10).
fn mesmo_arquivo_contido(u: &UnidadeGravada, v: &UnidadeGravada) -> bool {
    u.path == v.path
        && ((u.start_line < v.start_line && u.end_line >= v.end_line)
            || (v.start_line < u.start_line && v.end_line >= u.end_line))
}

/// Mesma `path` e faixas se intersectam (inclui o contido; separado para a
/// mensagem e para acompanhar a especificação passo a passo).
fn mesmo_arquivo_sobreposto(u: &UnidadeGravada, v: &UnidadeGravada) -> bool {
    u.path == v.path && u.start_line <= v.end_line && v.start_line <= u.end_line
}

/// O par semântico `(u, v)` já foi apontado pelo jscpd: existe um clone
/// cujos dois fragmentos sobrepõem `u` e `v` (em qualquer ordem).
fn coberto_pelo_jscpd(u: &UnidadeGravada, v: &UnidadeGravada, clones: &[(Faixa, Faixa)]) -> bool {
    clones.iter().any(|(fa, fb)| {
        (sobrepoe_faixa(u, fa) && sobrepoe_faixa(v, fb))
            || (sobrepoe_faixa(u, fb) && sobrepoe_faixa(v, fa))
    })
}

fn sobrepoe_faixa(u: &UnidadeGravada, f: &Faixa) -> bool {
    u.path == f.0 && u.start_line <= f.2 as i64 && (f.1 as i64) <= u.end_line
}

/// Sorteio estratificado com RNG própria (SplitMix64, sem dependência nova).
/// Cada faixa recebe `total/4` pares (o resto vai para as faixas mais altas,
/// nesta ordem). Faixa curta: completa com as vizinhas mais próximas e
/// anota; pares insuficientes no total: leva o que há e anota.
pub struct Amostragem {
    /// Selecionados na ordem final do arquivo, com a faixa de origem.
    pub selecionados: Vec<(Par, usize)>,
    /// Candidatos disponíveis por faixa.
    pub disponiveis: [usize; 4],
    /// Cota pedida por faixa.
    pub cotas: [usize; 4],
    pub notas: Vec<String>,
}

pub fn amostrar(pares: &[Par], total: usize, seed: u64) -> Amostragem {
    let mut por_faixa: [Vec<Par>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for p in pares {
        if let Some(f) = faixa_de(p.sim) {
            por_faixa[f].push(*p);
        }
    }
    let disponiveis = [
        por_faixa[0].len(),
        por_faixa[1].len(),
        por_faixa[2].len(),
        por_faixa[3].len(),
    ];
    let base = total / 4;
    let resto = total % 4;
    let cotas = [
        base + usize::from(resto > 0),
        base + usize::from(resto > 1),
        base + usize::from(resto > 2),
        base,
    ];
    let mut rng = SplitMix64(seed);
    for balde in por_faixa.iter_mut() {
        embaralhar(balde, &mut rng);
    }
    // Vizinhas por proximidade (a mais próxima primeiro).
    const VIZINHAS: [&[usize]; 4] = [&[1, 2, 3], &[0, 2, 3], &[1, 3, 0], &[2, 1, 0]];
    let mut notas = Vec::new();
    let mut selecionados: Vec<(Par, usize)> = Vec::new();
    let mut sobras: [Vec<Par>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for (f, balde) in por_faixa.into_iter().enumerate() {
        let quer = cotas[f].min(balde.len());
        selecionados.extend(balde[..quer].iter().map(|p| (*p, f)));
        sobras[f] = balde[quer..].to_vec();
        if quer < cotas[f] {
            notas.push(format!(
                "faixa {}: {} pares (cota {}; faltaram {})",
                FAIXAS[f].1,
                quer,
                cotas[f],
                cotas[f] - quer
            ));
        }
    }
    // Completa o que faltou com as vizinhas (na ordem embaralhada delas).
    let faltam = total.saturating_sub(selecionados.len());
    let mut ainda_faltam = faltam;
    // Ordem de prioridade: percorre as faixas com déficit na ordem 0..3.
    for f in 0..4 {
        while ainda_faltam > 0 && selecionados_por_faixa(&selecionados, f) < cotas[f] {
            let mut achou = false;
            for viz in VIZINHAS[f] {
                if let Some(p) = sobras[*viz].pop() {
                    selecionados.push((p, *viz));
                    notas.push(format!(
                        "faixa {} completada com par da faixa {}",
                        FAIXAS[f].1, FAIXAS[*viz].1
                    ));
                    ainda_faltam -= 1;
                    achou = true;
                    break;
                }
            }
            if !achou {
                break;
            }
        }
    }
    if ainda_faltam > 0 {
        notas.push(format!(
            "amostra com {} pares (pedidos {total}; só havia {} ≥ 0,85)",
            selecionados.len(),
            pares.len()
        ));
    }
    embaralhar(&mut selecionados, &mut rng);
    Amostragem {
        selecionados,
        disponiveis,
        cotas,
        notas,
    }
}

fn selecionados_por_faixa(sel: &[(Par, usize)], faixa: usize) -> usize {
    // Conta a cota da faixa como os pares com origem nela mais os que a
    // completaram? Não: a cota é por faixa pedida; aqui conta só origem.
    sel.iter().filter(|(_, f)| *f == faixa).count()
}

/// Gerador determinístico (SplitMix64 de Sebastiano Vigna, domínio público).
struct SplitMix64(u64);

impl SplitMix64 {
    fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn abaixo(&mut self, n: usize) -> usize {
        (self.proximo() % n.max(1) as u64) as usize
    }
}

fn embaralhar<T>(v: &mut [T], rng: &mut SplitMix64) {
    for i in (1..v.len()).rev() {
        let j = rng.abaixo(i + 1);
        v.swap(i, j);
    }
}

/// Renderiza o Markdown de calibração (similaridade só no comentário HTML).
#[allow(clippy::too_many_arguments)]
pub fn renderizar(
    modelo: &str,
    lang: &str,
    seed: u64,
    gerado_em: &str,
    origem: &str,
    units: &[UnidadeGravada],
    amostra: &Amostragem,
) -> String {
    let mut s = String::new();
    s.push_str("# Calibração semântica\n\n");
    s.push_str(&format!("Modelo: `{modelo}`\n"));
    s.push_str(&format!("Linguagem: `{lang}`\n"));
    s.push_str(&format!(
        "Semente: `{seed}` (mesma semente, mesmo arquivo)\n"
    ));
    s.push_str(&format!("Gerado em: {gerado_em} · origem: `{origem}`\n"));
    s.push_str(&format!(
        "Candidatos ≥ 0,85 por faixa: {} em {} · {} em {} · {} em {} · {} em {}\n",
        amostra.disponiveis[0],
        FAIXAS[0].1,
        amostra.disponiveis[1],
        FAIXAS[1].1,
        amostra.disponiveis[2],
        FAIXAS[2].1,
        amostra.disponiveis[3],
        FAIXAS[3].1,
    ));
    s.push_str(&format!(
        "Cotas: {} · {} · {} · {}\n",
        amostra.cotas[0], amostra.cotas[1], amostra.cotas[2], amostra.cotas[3]
    ));
    if amostra.notas.is_empty() {
        s.push_str("Notas: nenhuma (todas as faixas tinham pares suficientes)\n");
    } else {
        s.push_str("Notas:\n");
        for n in &amostra.notas {
            s.push_str(&format!("- {n}\n"));
        }
    }
    s.push_str(
        "\nComo rotular: troque `rótulo: ?` por `rótulo: dup` (duplicação de\n\
         verdade, vale refatorar), `rótulo: parecido` (semelhante, mas não vale\n\
         unificar) ou `rótulo: não`. `?` conta como sem resposta e sai do cálculo.\n\
         Não olhe a similaridade (ela está oculta nos comentários HTML no fim de\n\
         cada seção).\n",
    );
    for (i, (par, _)) in amostra.selecionados.iter().enumerate() {
        let a = &units[par.a];
        let b = &units[par.b];
        s.push_str(&format!("\n## Par {}\n", i + 1));
        s.push_str("rótulo: ?\n");
        s.push_str(&format!("A: {}\n", cabeca_unidade(a)));
        s.push_str(&format!("```{}\n", a.lang));
        s.push_str(&corpo_exibicao(&a.normalized));
        s.push_str("\n```\n");
        s.push_str(&format!("B: {}\n", cabeca_unidade(b)));
        s.push_str(&format!("```{}\n", b.lang));
        s.push_str(&corpo_exibicao(&b.normalized));
        s.push_str("\n```\n");
        s.push_str(&format!(
            "<!-- sim={:.4} a={} b={} -->\n",
            par.sim, a.hash, b.hash
        ));
    }
    s
}

fn cabeca_unidade(u: &UnidadeGravada) -> String {
    let nome = u.name.as_deref().unwrap_or("(sem nome)");
    let assinatura = u
        .signature
        .as_deref()
        .map(|s| format!("`{s}`"))
        .unwrap_or_else(|| "(sem assinatura)".to_string());
    format!("{}:{} · {} · {}", u.path, u.start_line, nome, assinatura)
}

/// Corpo normalizado para o arquivo: até 40 linhas e, por segurança, até
/// 3.000 caracteres (o normalizado do P10 é uma linha só, então sem o teto um
/// `main` de teste gigante viraria um arquivo de megabytes; o corte é
/// anotado no lugar).
fn corpo_exibicao(normalized: &str) -> String {
    let linhas: Vec<&str> = normalized.lines().take(40).collect();
    let mut texto = linhas.join("\n");
    let total_chars = texto.chars().count();
    if total_chars > 3_000 {
        let mut fim = 0usize;
        for (i, c) in texto.char_indices() {
            if texto[..i].chars().count() >= 3_000 {
                break;
            }
            fim = i + c.len_utf8();
        }
        texto = format!("{}… (+{} caracteres)", &texto[..fim], total_chars - 3_000);
    }
    texto
}

/// Rótulo lido de uma seção do arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotulo {
    Dup,
    Parecido,
    Nao,
    SemResposta,
}

/// Um par rotulado (a similaridade vem do comentário HTML).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemRotulado {
    pub sim: f32,
    pub rotulo: Rotulo,
}

/// Lê o Markdown rotulado. `?` (ou rótulo ausente) conta como sem resposta;
/// rótulo desconhecido é erro com o número da seção.
pub fn parse_rotulos(texto: &str) -> anyhow::Result<Vec<ItemRotulado>> {
    let mut itens = Vec::new();
    let mut secao: Option<usize> = None;
    let mut rotulo: Option<Rotulo> = None;
    let mut rotulo_visto = false;
    let flush = |secao: &Option<usize>,
                 rotulo: &Option<Rotulo>,
                 sim: &mut Option<f32>,
                 itens: &mut Vec<ItemRotulado>|
     -> anyhow::Result<()> {
        if secao.is_none() {
            return Ok(());
        }
        let n = secao.unwrap();
        let Some(sim_valor) = sim.take() else {
            anyhow::bail!("seção Par {n}: sem comentário `<!-- sim=... -->`");
        };
        itens.push(ItemRotulado {
            sim: sim_valor,
            rotulo: rotulo.unwrap_or(Rotulo::SemResposta),
        });
        Ok(())
    };
    let mut sim_atual: Option<f32> = None;
    for linha in texto.lines() {
        if let Some(resto) = linha.strip_prefix("## Par ") {
            flush(&secao, &rotulo, &mut sim_atual, &mut itens)?;
            let n: usize = resto
                .trim()
                .parse()
                .map_err(|_| anyhow::anyhow!("cabeçalho de par inválido: {linha:?}"))?;
            secao = Some(n);
            rotulo = None;
            rotulo_visto = false;
            continue;
        }
        if secao.is_none() {
            continue;
        }
        if let Some(valor) = linha.strip_prefix("rótulo:") {
            let v = valor.trim().to_lowercase();
            rotulo = Some(match v.as_str() {
                "dup" => Rotulo::Dup,
                "parecido" => Rotulo::Parecido,
                "não" | "nao" => Rotulo::Nao,
                "?" | "" => Rotulo::SemResposta,
                outro => {
                    let n = secao.unwrap_or(0);
                    anyhow::bail!(
                        "seção Par {n}: rótulo {outro:?} desconhecido (use dup | parecido | não | ?)"
                    );
                }
            });
            rotulo_visto = true;
            continue;
        }
        if let Some(dentro) = linha
            .strip_prefix("<!--")
            .and_then(|l| l.strip_suffix("-->"))
        {
            let mut sim: Option<f32> = None;
            for pedaco in dentro.split_whitespace() {
                if let Some(v) = pedaco.strip_prefix("sim=") {
                    sim = v.parse().ok();
                }
            }
            if let Some(v) = sim {
                sim_atual = Some(v);
            }
            let _ = rotulo_visto;
        }
    }
    flush(&secao, &rotulo, &mut sim_atual, &mut itens)?;
    Ok(itens)
}

/// Uma linha da tabela do `score`.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaScore {
    pub limiar: f32,
    /// Rotulados com `sim >= limiar`.
    pub acima: usize,
    /// `dup` com `sim >= limiar`.
    pub dups_acima: usize,
    /// `dups_acima / acima` (None se ninguém acima).
    pub precisao: Option<f32>,
    /// `dup` com `sim < limiar` (ficariam de fora).
    pub dups_fora: usize,
}

/// Pontua os rótulos em todos os limiares; devolve as linhas, quantos `dup`
/// no total e quantos sem resposta.
pub fn pontuar(itens: &[ItemRotulado]) -> (Vec<LinhaScore>, usize, usize) {
    let rotulados: Vec<&ItemRotulado> = itens
        .iter()
        .filter(|i| i.rotulo != Rotulo::SemResposta)
        .collect();
    let sem_resposta = itens.len() - rotulados.len();
    let total_dup = rotulados.iter().filter(|i| i.rotulo == Rotulo::Dup).count();
    let linhas = limiares()
        .into_iter()
        .map(|limiar| {
            let acima = rotulados.iter().filter(|i| i.sim >= limiar).count();
            let dups_acima = rotulados
                .iter()
                .filter(|i| i.sim >= limiar && i.rotulo == Rotulo::Dup)
                .count();
            LinhaScore {
                limiar,
                acima,
                dups_acima,
                precisao: if acima == 0 {
                    None
                } else {
                    Some(dups_acima as f32 / acima as f32)
                },
                dups_fora: total_dup.saturating_sub(dups_acima),
            }
        })
        .collect();
    (linhas, total_dup, sem_resposta)
}

/// O menor limiar com precisão ≥ 0,7 (critério da fase 5: 14 de 20).
pub fn sugestao(linhas: &[LinhaScore]) -> Option<f32> {
    linhas
        .iter()
        .filter(|l| l.precisao.is_some_and(|p| p >= 0.7))
        .map(|l| l.limiar)
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
}

/// `0.93` → `0,93` (convenção do repositório: vírgula decimal no texto).
pub fn fmt_limiar(v: f32) -> String {
    format!("{v:.2}").replace('.', ",")
}

/// Sanitiza o nome do modelo para o nome do arquivo (`/` e `:` viram `-`).
pub fn modelo_para_arquivo(modelo: &str) -> String {
    modelo
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// Todos os vetores de um modelo (`hash → vetor`), para o todos-contra-todos.
pub fn carrega_vetores(store: &Store, model: &str) -> anyhow::Result<HashMap<String, Vec<f32>>> {
    store.vetores_modelo(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unidade(hash: &str, path: &str, inicio: i64, fim: i64, normalized: &str) -> UnidadeGravada {
        UnidadeGravada {
            hash: hash.to_string(),
            lang: "rust".to_string(),
            path: path.to_string(),
            name: Some("f".to_string()),
            kind: "function".to_string(),
            start_line: inicio,
            end_line: fim,
            loc: 3,
            ast_nodes: 10,
            signature: Some("fn f()".to_string()),
            normalized: normalized.to_string(),
            parent: None,
            excluded: false,
            is_test: false,
        }
    }

    fn mapa(pinos: &[(&str, Vec<f32>)]) -> HashMap<String, Vec<f32>> {
        pinos
            .iter()
            .map(|(h, v)| ((*h).to_string(), v.clone()))
            .collect()
    }

    /// Critério 2a: só pares ≥ 0,85 viram candidatos; faixas certas.
    #[test]
    fn faixas_e_corte() {
        // A=[1,0]; B≈0,98 (f0); C≈0,95 (f1); D≈0,92 (f2); E≈0,87 (f3); F=0,70 (fora).
        let units = vec![
            unidade("ha", "a.rs", 1, 5, "a"),
            unidade("hb", "b.rs", 1, 5, "b"),
            unidade("hc", "c.rs", 1, 5, "c"),
            unidade("hd", "d.rs", 1, 5, "d"),
            unidade("he", "e.rs", 1, 5, "e"),
            unidade("hf", "f.rs", 1, 5, "f"),
        ];
        let vetores = mapa(&[
            ("ha", vec![1.0, 0.0]),
            ("hb", vec![0.98, 0.199]),
            ("hc", vec![0.95, 0.3122]),
            ("hd", vec![0.92, 0.3919]),
            ("he", vec![0.87, 0.493]),
            ("hf", vec![0.0, 1.0]),
        ]);
        let pares = candidatos(&units, &vetores, &[]);
        // Pares com A: 0,98/0,95/0,92/0,87 entram; F=[0,1] dá no máximo 0,49
        // (com E) e fica fora de todos os pares. Entre si, B·C≈0,993 (f0)
        // também entra — a estratificação conta por faixa, não por unidade.
        assert!(!pares.is_empty());
        for p in &pares {
            assert!(p.sim >= SIM_MINIMA, "{p:?}");
        }
        let com_a: Vec<f32> = pares.iter().filter(|p| p.a == 0).map(|p| p.sim).collect();
        assert_eq!(com_a.len(), 4, "{pares:?}");
        assert!(com_a.iter().any(|s| faixa_de(*s) == Some(0)));
        assert!(com_a.iter().any(|s| faixa_de(*s) == Some(1)));
        assert!(com_a.iter().any(|s| faixa_de(*s) == Some(2)));
        assert!(com_a.iter().any(|s| faixa_de(*s) == Some(3)));
        // F não aparece em nenhum par.
        assert!(pares.iter().all(|p| p.a != 5 && p.b != 5));
    }

    /// Critério 2b: pares contidos, sobrepostos e do jscpd não aparecem.
    #[test]
    fn filtros_contido_sobreposto_jscpd() {
        let vetores = mapa(&[("h1", vec![1.0, 0.0]), ("h2", vec![0.98, 0.199])]);
        // Contido: mesma faixa de arquivo, um dentro do outro.
        let contidas = vec![
            unidade("h1", "a.rs", 1, 20, "externa"),
            unidade("h2", "a.rs", 5, 10, "interna"),
        ];
        assert!(candidatos(&contidas, &vetores, &[]).is_empty());
        // Sobreposto sem conter: mesmo arquivo, faixas que se cruzam.
        let cruzadas = vec![
            unidade("h1", "a.rs", 1, 10, "x"),
            unidade("h2", "a.rs", 8, 15, "y"),
        ];
        assert!(candidatos(&cruzadas, &vetores, &[]).is_empty());
        // Arquivos diferentes, sem jscpd: o par aparece.
        let fora = vec![
            unidade("h1", "a.rs", 1, 10, "x"),
            unidade("h2", "b.rs", 1, 10, "y"),
        ];
        assert_eq!(candidatos(&fora, &vetores, &[]).len(), 1);
        // Mesmo par, mas coberto por um clone literal: some.
        let clones = vec![(("a.rs".to_string(), 1, 10), ("b.rs".to_string(), 1, 10))];
        assert!(candidatos(&fora, &vetores, &clones).is_empty());
        // Clone de outro par não filtra (ordem trocada também vale).
        let outros = vec![(("a.rs".to_string(), 50, 60), ("b.rs".to_string(), 50, 60))];
        assert_eq!(candidatos(&fora, &vetores, &outros).len(), 1);
    }

    /// Línguas diferentes não se comparam (o limiar vale por linguagem).
    #[test]
    fn linguas_diferentes_nao_comparam() {
        let mut a = unidade("h1", "a.rs", 1, 10, "x");
        a.lang = "rust".to_string();
        let mut b = unidade("h2", "b.dart", 1, 10, "y");
        b.lang = "dart".to_string();
        let vetores = mapa(&[("h1", vec![1.0, 0.0]), ("h2", vec![0.98, 0.199])]);
        assert!(candidatos(&[a, b], &vetores, &[]).is_empty());
    }

    /// Critério 2c: estratificação respeita cotas; mesma semente, mesmo texto.
    #[test]
    fn estratifica_e_deterministica() {
        // 8 pares: 2 por faixa.
        let pares: Vec<Par> = [0.99, 0.98, 0.96, 0.95, 0.93, 0.91, 0.89, 0.86]
            .into_iter()
            .enumerate()
            .map(|(i, sim)| Par {
                a: i,
                b: i + 100,
                sim,
            })
            .collect();
        let a1 = amostrar(&pares, 4, SEED_CALIBRACAO);
        let a2 = amostrar(&pares, 4, SEED_CALIBRACAO);
        assert_eq!(a1.cotas, [1, 1, 1, 1]);
        assert_eq!(a1.selecionados.len(), 4);
        // Uma por faixa de origem.
        let mut faixas: Vec<usize> = a1.selecionados.iter().map(|(_, f)| *f).collect();
        faixas.sort();
        assert_eq!(faixas, vec![0, 1, 2, 3]);
        // Determinística: mesma semente, mesmos pares na mesma ordem.
        assert_eq!(a1.selecionados, a2.selecionados);
        assert_eq!(a1.notas, a2.notas);
        // Semente diferente quase sempre muda a ordem (8 pares embaralhados);
        // o que importa é que a função aceita qualquer semente sem falhar.
        let a3 = amostrar(&pares, 8, 7);
        assert_eq!(a3.selecionados.len(), 8);
    }

    /// Faixa vazia: completa com a vizinha e anota.
    #[test]
    fn faixa_vazia_completa_e_anota() {
        let pares: Vec<Par> = [0.99, 0.98, 0.97, 0.96, 0.95]
            .into_iter()
            .enumerate()
            .map(|(i, sim)| Par {
                a: i,
                b: i + 100,
                sim,
            })
            .collect();
        let a = amostrar(&pares, 4, SEED_CALIBRACAO);
        assert_eq!(a.selecionados.len(), 4);
        assert!(
            a.notas
                .iter()
                .any(|n| n.contains("completada") || n.contains("cota") || n.contains("faltaram")),
            "sem anotação: {:?}",
            a.notas
        );
    }

    fn markdown_teste() -> &'static str {
        "# Calibração semântica\n\
         \n\
         ## Par 1\n\
         rótulo: dup\n\
         A: a.rs:1 · f · `fn f()`\n\
         ```rust\n\
         x\n\
         ```\n\
         B: b.rs:1 · g · `fn g()`\n\
         ```rust\n\
         y\n\
         ```\n\
         <!-- sim=0.9900 a=h1 b=h2 -->\n\
         \n\
         ## Par 2\n\
         rótulo: dup\n\
         A: a.rs:9 · f · `fn f()`\n\
         ```rust\n\
         x\n\
         ```\n\
         B: b.rs:9 · g · `fn g()`\n\
         ```rust\n\
         y\n\
         ```\n\
         <!-- sim=0.9600 a=h3 b=h4 -->\n\
         \n\
         ## Par 3\n\
         rótulo: parecido\n\
         A: a.rs:20 · f · `fn f()`\n\
         ```rust\n\
         x\n\
         ```\n\
         B: b.rs:20 · g · `fn g()`\n\
         ```rust\n\
         y\n\
         ```\n\
         <!-- sim=0.9100 a=h5 b=h6 -->\n\
         \n\
         ## Par 4\n\
         rótulo: ?\n\
         A: a.rs:30 · f · `fn f()`\n\
         ```rust\n\
         x\n\
         ```\n\
         B: b.rs:30 · g · `fn g()`\n\
         ```rust\n\
         y\n\
         ```\n\
         <!-- sim=0.8600 a=h7 b=h8 -->\n"
    }

    /// Critério 2d: `score` ignora `?`, calcula a precisão e sugere o limiar.
    #[test]
    fn score_precisao_e_sugestao() {
        let itens = parse_rotulos(markdown_teste()).unwrap();
        assert_eq!(itens.len(), 4);
        let (linhas, total_dup, sem_resposta) = pontuar(&itens);
        assert_eq!((total_dup, sem_resposta), (2, 1));
        // Em 0,99: só o primeiro → precisão 1. Em 0,91: 2/3 ≈ 0,667.
        let l99 = linhas
            .iter()
            .find(|l| (l.limiar - 0.99).abs() < 1e-6)
            .unwrap();
        assert_eq!((l99.acima, l99.dups_acima), (1, 1));
        assert!((l99.precisao.unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(l99.dups_fora, 1);
        let l92 = linhas
            .iter()
            .find(|l| (l.limiar - 0.92).abs() < 1e-6)
            .unwrap();
        assert_eq!((l92.acima, l92.dups_acima), (2, 2));
        let l91 = linhas
            .iter()
            .find(|l| (l.limiar - 0.91).abs() < 1e-6)
            .unwrap();
        assert_eq!((l91.acima, l91.dups_acima), (3, 2));
        // O menor limiar com precisão ≥ 0,7 é 0,92 (em 0,91 cai para 2/3).
        assert_eq!(sugestao(&linhas), Some(0.92));
    }

    #[test]
    fn rotulo_desconhecido_erro_com_secao() {
        let texto = "## Par 3\nrótulo: talvez\n<!-- sim=0.9000 a=x b=y -->\n";
        let erro = parse_rotulos(texto).unwrap_err();
        assert!(format!("{erro:#}").contains("Par 3"), "{erro:#}");
    }
}

/// `calibrate sample`: garante unidades e vetores para o modelo, calcula os
/// pares, sorteia a amostra estratificada e escreve o Markdown. Devolve o
/// código de saída (0 = arquivo escrito).
///
/// (Fica depois do `mod tests` de propósito — os testes cobrem a lógica pura
/// acima; o comando é IO.)
#[allow(clippy::too_many_arguments, clippy::items_after_test_module)]
pub fn cmd_sample(
    root: &Root,
    config: &Config,
    modelo: &str,
    lang: Option<&str>,
    pares: usize,
    saida: Option<&str>,
) -> i32 {
    if modelo.trim().is_empty() {
        eprintln!("--model é obrigatório (ex.: --model unclemusclez/jina-embeddings-v2-base-code)");
        return 1;
    }
    let lang_nome = match lang.map(|l| l.to_lowercase()) {
        None => None,
        Some(l) if l == "dart" || l == "rust" => Some(l),
        Some(outra) => {
            eprintln!("--lang deve ser \"dart\" ou \"rust\" (veio \"{outra}\")");
            return 1;
        }
    };
    if pares == 0 {
        eprintln!("--pairs deve ser ao menos 1");
        return 1;
    }
    let mut loja = match Store::open(root) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    if let Err(e) = crate::units::refresh_units(root, config, &mut loja) {
        eprintln!("aviso: unidades indisponíveis: {e:#}");
    }
    let ollama = match Ollama::novo(&config.semantic.ollama_url, modelo) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    match ollama.check() {
        Ok(OllamaStatus::Pronto { .. }) => {}
        Ok(OllamaStatus::ForaDoAr(detalhe)) => {
            eprintln!("Ollama fora do ar ({detalhe}); suba com `ollama serve` e rode de novo");
            return 1;
        }
        Ok(OllamaStatus::ModeloAusente(nome)) => {
            eprintln!("modelo {nome:?} não baixado (rode `ollama pull {nome}`) e rode de novo");
            return 1;
        }
        Err(e) => {
            eprintln!("Ollama indisponível: {e:#}");
            return 1;
        }
    }
    let funcoes = match loja.funcoes() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("histórico indisponível: {e:#}");
            return 1;
        }
    };
    match ensure_vectors(
        &mut loja,
        &ollama,
        &funcoes,
        config.semantic.batch_size,
        config.semantic.skip_tests,
    ) {
        Ok(s) => tracing::info!(
            "embeddings para calibração: {} elegíveis, {} em cache, {} novos",
            s.needed,
            s.cached,
            s.embedded
        ),
        Err(e) => {
            eprintln!("embeddings indisponíveis: {e:#}");
            return 1;
        }
    }
    // Elegíveis na mesma regra do P11 (+ filtro de linguagem), em ordem
    // determinística (os índices dos pares apontam para esta ordem).
    let mut units: Vec<UnidadeGravada> = elegiveis(&funcoes, config.semantic.skip_tests)
        .into_iter()
        .filter(|u| lang_nome.as_deref().is_none_or(|l| u.lang == l))
        .cloned()
        .collect();
    units.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.start_line.cmp(&b.start_line))
            .then(a.hash.cmp(&b.hash))
    });
    if units.is_empty() {
        eprintln!("nenhuma unidade elegível para calibrar");
        return 1;
    }
    let vetores = match carrega_vetores(&loja, modelo) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("vetores indisponíveis: {e:#}");
            return 1;
        }
    };
    let clones = match crate::collectors::jscpd::collect(
        root,
        root.path(),
        config,
        config.jscpd.min_tokens as u32,
    ) {
        Ok(rel) => {
            let rel = crate::collectors::jscpd::filtrar_excluidos(rel, &config.general.exclude);
            rel.pares()
        }
        Err(e) => {
            eprintln!("aviso: jscpd indisponível ({e}); filtro literal desativado");
            Vec::new()
        }
    };
    let pares_todos = candidatos(&units, &vetores, &clones);
    let amostra = amostrar(&pares_todos, pares, SEED_CALIBRACAO);
    let lang_nome = lang_nome.unwrap_or_else(|| "all".to_string());
    let (ts, _) = crate::store::agora();
    let texto = renderizar(
        modelo,
        &lang_nome,
        SEED_CALIBRACAO,
        &ts,
        &root.path().display().to_string(),
        &units,
        &amostra,
    );
    let caminho = match saida {
        Some(s) => std::path::PathBuf::from(s),
        None => std::path::PathBuf::from(format!(
            "docs/calibracao/{}-{lang_nome}.md",
            modelo_para_arquivo(modelo)
        )),
    };
    if let Some(pai) = caminho.parent()
        && !pai.as_os_str().is_empty()
        && let Err(e) = std::fs::create_dir_all(pai)
    {
        eprintln!("não foi possível criar {}: {e:#}", pai.display());
        return 1;
    }
    if let Err(e) = std::fs::write(&caminho, &texto) {
        eprintln!("não foi possível escrever {}: {e:#}", caminho.display());
        return 1;
    }
    println!(
        "amostra {} ({} pares; {} candidatos ≥ 0,85)",
        caminho.display(),
        amostra.selecionados.len(),
        pares_todos.len()
    );
    for n in &amostra.notas {
        println!("nota: {n}");
    }
    println!(
        "rotule o arquivo e rode: calibrate score --labels {}",
        caminho.display()
    );
    0
}

/// `calibrate score`: lê o Markdown rotulado, imprime a tabela por limiar e
/// sugere o menor limiar com precisão ≥ 0,7. Devolve o código de saída.
#[allow(clippy::items_after_test_module)]
pub fn cmd_score(labels: &str) -> i32 {
    let texto = match std::fs::read_to_string(labels) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não foi possível ler {labels}: {e:#}");
            return 1;
        }
    };
    let itens = match parse_rotulos(&texto) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{e:#}");
            return 1;
        }
    };
    let (linhas, total_dup, sem_resposta) = pontuar(&itens);
    let rotulados = itens.len() - sem_resposta;
    println!(
        "calibração {labels}: {rotulados} rotulados, {sem_resposta} sem resposta, {total_dup} dup"
    );
    println!("limiar  pares>=  dup>=  precisão  dup fora");
    for l in &linhas {
        let prec = l
            .precisao
            .map(|p| format!("{:.2}", p).replace('.', ","))
            .unwrap_or_else(|| "—".to_string());
        println!(
            "{}  {:>6}  {:>5}  {:>8}  {:>8}",
            fmt_limiar(l.limiar),
            l.acima,
            l.dups_acima,
            prec,
            l.dups_fora
        );
    }
    match sugestao(&linhas) {
        Some(t) => println!(
            "sugestão: limiar {} (menor com precisão ≥ 0,70)",
            fmt_limiar(t)
        ),
        None => println!("sugestão: nenhum limiar atinge precisão ≥ 0,70"),
    }
    0
}
