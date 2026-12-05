//! Semântica local: embeddings pelo Ollama + cache de vetores (P11).
//!
//! O P12 usa o cache para achar vizinhos; o P13 agrupa em clusters.

pub mod ollama;
pub mod vectors;

pub use ollama::{LIMITE_CHARS, Ollama, OllamaStatus, corta};
pub use vectors::{EmbedStats, elegiveis, ensure_vectors};
