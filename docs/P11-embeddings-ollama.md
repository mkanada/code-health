# P11 — Embeddings pelo Ollama e o cache de vetores

## Objetivo

Transformar as unidades do P10 em vetores com o Ollama local, guardando-os no SQLite
por `(hash, modelo)`, para que só o que é novo vá ao modelo. Ainda sem clusters.

## Dependência

```toml
reqwest = { version = "0.13", default-features = false, features = ["json", "blocking"] }
```

(Confira os nomes das features na versão; sem TLS: só `http://localhost`.)

## Cliente (`src/semantic/ollama.rs`)

```rust
pub struct Ollama { base: Url, model: String, client: reqwest::blocking::Client }
impl Ollama {
    pub fn check(&self) -> Result<OllamaStatus>;              // GET /api/version e /api/tags
    pub fn embed(&self, inputs: &[&str]) -> Result<Vec<Vec<f32>>>; // POST /api/embed
}
```

- **Só localhost:** recuse `ollama_url` cujo host não seja `localhost`, `127.0.0.1` ou
  `::1` (o código não sai da máquina). Mensagem clara.
- `check`: servidor fora do ar → `OllamaStatus::Down`; modelo não baixado →
  `ModelMissing(nome)` com a dica `ollama pull <nome>`. A semântica fica desligada com
  aviso; **nunca** baixe o modelo sozinho.
- `embed`: `{"model": ..., "input": [...], "truncate": true}`; resposta
  `{"embeddings": [[...], ...]}` (confira com a amostra `ollama-embed.json`). Timeout
  por lote de 120 s. Normalize cada vetor para norma 1 se o P01 mostrou que o modelo
  não devolve normalizado (confira a norma sempre; custo é baixo).
- Lotes de `semantic.batch_size`. Entrada maior que o contexto do modelo: corte o texto
  normalizado em ~6.000 caracteres antes de enviar e marque a unidade `truncated`.

## Cache (`src/semantic/vectors.rs`)

- Vetor como BLOB de `f32` little-endian (`dim * 4` bytes). `dim` gravado junto.
- `fn ensure_vectors(store, ollama, units) -> Result<EmbedStats>`: pega as unidades
  elegíveis (não `excluded`, não `test`), consulta quais `(hash, model)` faltam, manda só
  essas em lotes, grava cada lote numa transação (se cair no meio, o que foi gravado
  fica). `EmbedStats { needed, cached, embedded, elapsed, tokens_est }`.
- Unidades com o mesmo hash compartilham o vetor (o hash é do texto normalizado).
- Trocar de `model` na config não apaga os vetores do outro modelo (permite comparar no
  P12).
- Progresso no log (`info`): `embeddings: 320/1.204 (27%)`.

## Onde roda

- `snapshot` chama `refresh_units` e `ensure_vectors` (é onde o primeiro embedding,
  lento, acontece).
- Comando de depuração: `code-health report embed-stats` (quantas unidades, quantas com
  vetor por modelo, tamanho em disco).
- `semantic.model` vazio (o padrão até o P12) → nada é embedado e o aviso diz
  `semântica desligada: escolha o modelo em [semantic] model (ver P12)`. Para este passo,
  use nos testes o modelo baixado no P01, passado pela config do teste.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Teste de unidade sem Ollama: um servidor HTTP falso (thread com `std::net::TcpListener`
   ou `tiny_http` como dev-dependency) responde `/api/embed`; o cliente monta o pedido
   certo, lê a resposta, normaliza e trata 404 de modelo e conexão recusada.
3. Teste com `ollama_url = "http://192.168.0.10:11434"` → recusado.
4. Teste de cache (servidor falso que conta chamadas): segunda `ensure_vectors` sem
   mudança faz **zero** chamadas; alterar uma função faz uma chamada com uma entrada; duas
   unidades de mesmo hash geram uma entrada só.
5. Teste real (`#[ignore]`, rodado à mão com `cargo test -- --ignored`, e anotado): no
   `mini`, com o Ollama de pé, `ensure_vectors` grava vetores de dimensão igual à do P01
   e norma 1 ± 1e-3.
6. Medição real no `zywny-aprendizado`: unidades elegíveis, tempo do primeiro embedding
   completo, tempo do segundo (tem de ser só a consulta ao banco, < 2 s) e tamanho do
   `health.db`. Anote.
7. `docs/notas/P11.md`; commit `P11: ...`.
