//! Semântica local: embeddings pelo Ollama + cache de vetores (P11).
//!
//! O P12 usa o cache para achar vizinhos; o P13 agrupa em clusters.

pub mod calibrate;
pub mod ollama;
pub mod vectors;

pub use calibrate::{
    Amostragem, ItemRotulado, LinhaScore, Par, Rotulo, SEED_CALIBRACAO, SIM_MINIMA, amostrar,
    candidatos, carrega_vetores, faixa_de, limiares, modelo_para_arquivo, parse_rotulos, pontuar,
    renderizar, similaridade, sugestao,
};
pub use ollama::{LIMITE_CHARS, Ollama, OllamaStatus, corta};
pub use vectors::{EmbedStats, elegiveis, ensure_vectors};
