# MCP local de saúde de código — especificação

Cópia da especificação original (Claude Doc "MCP local de saúde de código —
especificação", 04/12/2026). É a referência do **o quê**; os passos `P01` a `P15`
dizem o **como** e **em que ordem**. Se um passo contradiz esta página, vale o passo
(ele foi escrito depois, com decisões a mais), e a contradição vai para as notas do
passo (`docs/notas/`).

## Objetivo e princípios

O servidor MCP local `code-health` entrega ao Claude Code métricas do repositório:
tamanho, complexidade, duplicação literal e semântica, código e dependências sem
uso, e a evolução disso no tempo. O código-fonte não sai da máquina e não entra
inteiro no contexto.

- **Tudo local:** as ferramentas de linha de comando rodam na máquina, os embeddings
  vêm do Ollama em `localhost:11434` e o histórico fica em SQLite.
- **Respostas curtas:** cada tool devolve um resumo ranqueado (top N) dentro de um
  limite de tokens. Detalhes só aparecem quando pedidos, por arquivo ou por cluster.
- **Código sob demanda:** um trecho só entra no contexto quando o Claude pede algo
  específico, como os membros de um cluster que vai refatorar.
- **Incremental:** o cache é indexado pelo hash do conteúdo; só o que mudou é
  processado de novo.
- **Rust e Dart/Flutter em primeiro lugar:** as outras linguagens recebem pelo menos
  contagem e duplicação literal (`scc` e `jscpd`).
- **Somente leitura:** o servidor nunca altera o repositório analisado e não usa
  nenhum `--fix`. A única escrita permitida é dentro de `.code-health/` (ver P02).

## Arquitetura

```
Claude Code ──stdio (JSON-RPC MCP)──► code-health serve
                                         │
                ┌────────────────────────┼──────────────────────────┐
                ▼                        ▼                          ▼
      coletores (processos)      pipeline semântico           SQLite
      scc, jscpd, clippy,        ignore → tree-sitter →       .code-health/health.db
      cargo-shear, dart          normalização → blake3 →      (snapshots, métricas,
      analyze, dart_code_linter, Ollama /api/embed →          unidades, embeddings,
      git log                    vizinhos → clusters          clusters)
```

O pipeline semântico também lê os arquivos do repositório. O único serviço acessado
pela rede é o Ollama, e só em localhost.

## Ferramentas externas

O servidor não mede nada por conta própria, exceto a duplicação semântica. Ele chama
as ferramentas abaixo, lê a saída em JSON e a condensa.

| Ferramenta | O que mede | Linguagens | Instalação | Saída lida |
|---|---|---|---|---|
| scc (boyter/scc, Go) | Linhas, complexidade estimada por arquivo, ULOC/DRYness | Todas | Binário do release no GitHub ou `go install` | `scc --by-file --format json` |
| jscpd v5 | Duplicação literal e quase literal (tokens, Rabin-Karp) | Mais de 220, incluindo Rust e Dart | `cargo install jscpd` | reporter json |
| cargo clippy | Lints, entre eles `cognitive_complexity` e `too_many_lines` | Rust | `rustup component add clippy` | `--message-format=json` |
| cargo-shear | Dependências sem uso ou na seção errada; `.rs` fora da árvore de módulos | Rust | `cargo install cargo-shear` | `--format=json` |
| dart analyze | Erros, avisos e lints do analisador | Dart | Vem no SDK | `--format=json` |
| dart_code_linter | Complexidade ciclomática, aninhamento, parâmetros; arquivos e código sem uso | Dart | pub.dev | reporter JSON |
| git | Frequência de alteração (churn) por arquivo, para hotspots | Todas | Já instalado | `git log --numstat` |
| Ollama + modelo de código | Vetores para a duplicação semântica | As que o tree-sitter extrair | `ollama pull <modelo>` | `POST /api/embed` |

Atenção: o crate `scc` do crates.io **não** é a ferramenta; a ferramenta é o binário
Go `boyter/scc`.

## Catálogo de tools MCP

São 12 tools. `review_changes` é a mais importante no dia a dia, porque segura o
crescimento do código novo antes que ele vire dívida. Todas aceitam `path` (padrão: a
raiz do projeto) e `top_n` (padrão: 10).

| Tool | Entrada principal | Saída | Teto de tokens |
|---|---|---|---|
| `health_summary` | `path` | Totais por linguagem e crate/pacote, 10 maiores arquivos, 10 mais complexos, % de duplicação, número de itens sem uso e variação desde o último snapshot | 1.500 |
| `review_changes` | `base` (ex.: `main`) | Só os arquivos alterados em relação à base: linhas acrescentadas, funções novas acima do limite e clusters semânticos que envolvem código novo | 1.500 |
| `largest_units` | `kind` = `file` ou `function` | Ranking com linhas, complexidade e churn | 1.000 |
| `hotspots` | `since` (ex.: `90d`) | Arquivos ordenados por complexidade × churn | 1.000 |
| `duplicates_literal` | `min_tokens` | Pares de trechos (`arquivo:linhas`), tamanho em tokens e % do total | 1.500 |
| `duplicates_semantic` | `threshold`, `scope` = `all` ou `changed` | Clusters com id, membros (`arquivo:linha`, nome, assinatura) e similaridade média; sem corpo de código | 2.000 |
| `cluster_detail` | `cluster_id`, `max_lines` | Código dos membros, sem comentários, cortado em `max_lines` | Definido por `max_lines` |
| `ignore_cluster` | `cluster_id`, `reason` | Confirmação; o cluster deixa de aparecer | 100 |
| `dead_code` | `path` | Dependências Rust sem uso, `.rs` fora da árvore de módulos, arquivos e membros Dart sem uso | 1.000 |
| `lint_summary` | `path` | Contagem por regra (clippy e dart analyze) e arquivos com mais ocorrências | 1.000 |
| `snapshot` | `label` (opcional) | Grava as métricas atuais no SQLite, ligadas ao commit | 200 |
| `trend` | `metric`, `last_n` | Série da métrica pelos snapshots | 500 |

O teto de tokens vale para o texto que a tool devolve: quando passa, a lista é cortada
e termina com `+N itens; peça top_n maior`.

## Duplicação semântica com embeddings

Acha funções e blocos que fazem a mesma coisa escritos de outro jeito (clones tipo 3
e 4), que o jscpd não enxerga. Nove etapas:

1. **Descoberta:** lista `.rs` e `.dart` respeitando o `.gitignore`; descarta gerados
   e builds (`*.g.dart`, `*.freezed.dart`, `target/`, `build/`).
2. **Extração com tree-sitter:** funções, métodos e closures grandes; blocos de `if`,
   `match` e laços. Os nomes dos nós vêm do `node-types.json` de cada gramática. Para
   Dart, testar `tree-sitter-dart` e o fork `tree-sitter-dart-orchard`.
3. **Normalização:** remove comentários, separa a assinatura (vai para o relatório,
   não para o vetor), descarta unidades abaixo de um mínimo de nós da AST (40 para
   funções, 60 para blocos).
4. **Cache:** o hash blake3 do texto normalizado vira a chave `(hash, modelo) → vetor`
   no SQLite. Só unidades novas ou alteradas vão para o modelo.
5. **Embedding em lote:** `POST /api/embed` com um array em `input`. O Ollama devolve
   vetores com norma 1; o cosseno é o produto escalar.
6. **Vizinhos:** todos contra todos com rayon até algumas dezenas de milhares de
   unidades. Acima disso, índice aproximado (HNSW).
7. **Filtro:** pares acima do limiar (começar em 0,92 e calibrar). Descarta pares em
   que uma unidade está dentro da outra e pares que o jscpd já reportou.
8. **Agrupamento:** union-find em componentes conexos; clusters ordenados por número
   de membros × linhas médias.
9. **Triagem:** os clusters marcados com `ignore_cluster` ficam salvos e não voltam,
   mesmo que o código mude pouco. A chave é o conjunto de hashes dos membros.

**Modelo:** padrão configurável `jina-embeddings-v2-base-code` via Ollama (roda em
CPU). Alternativas: CodeRankEmbed (137M, contexto 8.192, MIT);
jina-code-embeddings 0.5b/1.5b (CC BY-NC 4.0, limita uso comercial).
`nomic-embed-code` (7B) é pesado demais para cada commit.

**Falsos positivos no Flutter:** `build()`, `copyWith`, `toJson`/`fromJson`,
`==`/`hashCode`, `props` e testes se parecem sem serem duplicação. Mitigação: nomes
excluídos no `code-health.toml`, limiar por linguagem e calibração com ~30 pares
rotulados à mão.

## Histórico e tendências

Cada snapshot grava as métricas ligadas ao commit em `.code-health/health.db`.

| Tabela | Colunas | Para quê |
|---|---|---|
| `snapshots` | `id, ts, commit, branch, label` | Um registro por medição |
| `metrics` | `snapshot_id, scope (repo, crate, pacote, arquivo), key, value` | Métricas em formato genérico |
| `units` | `hash, lang, path, name, start_line, end_line, loc, ast_nodes` | Unidades do tree-sitter |
| `embeddings` | `hash, model, dim, vector (BLOB)` | Cache de vetores |
| `clusters` | `id, snapshot_id, members_key, similarity, status (aberto, ignorado, resolvido)` | Clusters e triagem |
| `cluster_members` | `cluster_id, unit_hash, path, start_line` | Membros |

Alertas (limites no `code-health.toml`, valores iniciais):

- Total de linhas cresceu mais de 10% desde o snapshot anterior.
- Arquivo novo com mais de 500 linhas, ou função nova com mais de 80.
- Percentual de duplicação literal subiu mais de 1 ponto.
- Algum cluster semântico novo envolve código alterado.

## Stack

Um binário, `code-health`, com `serve` (MCP via stdio) e `report`/`check` (linha de
comando, para hooks e CI), sobre a mesma biblioteca.

| Crate | Uso |
|---|---|
| `rmcp` | SDK oficial de MCP em Rust (features `server`, `macros`, `transport-io`; macros `#[tool_router]`, `#[tool]`) |
| `schemars` | JSON Schema dos parâmetros |
| `tokio`, `serde`, `serde_json` | Runtime e leitura das saídas JSON |
| `tree-sitter`, `tree-sitter-rust`, `tree-sitter-dart` (ou `-orchard`) | Extração de unidades |
| `rusqlite` (feature `bundled`) | Histórico e cache |
| `reqwest` | Cliente HTTP do Ollama |
| `blake3`, `ignore`, `rayon`, `toml` | Hash, varredura com `.gitignore`, paralelismo, configuração |
| `tracing` | Logs **sempre em stderr** (o stdout é o canal MCP) |

Cada coletor roda o comando com timeout e, se a ferramenta não está instalada,
devolve "não disponível" em vez de falhar a tool. Operações demoradas (clippy, o
primeiro embedding) rodam no `snapshot`; as outras tools leem o último resultado em
cache e avisam quando ele está desatualizado.

## Registro no Claude Code

Escopo do usuário (todos os projetos; cada sessão analisa o diretório em que abriu):

```sh
cargo install --path ~/IdeaProjects/code-health
claude mcp add --scope user code-health -- code-health serve
```

Fixar num projeto, pelo git (`.mcp.json` na raiz):

```json
{ "mcpServers": { "code-health": { "command": "code-health", "args": ["serve"] } } }
```

Trecho para o `CLAUDE.md` do projeto: ver P15.

Trava automática: um hook `Stop` roda `code-health check --base main --hook`; saindo
com código 2, a mensagem no stderr volta ao Claude, que resolve os alertas antes de
encerrar. O mesmo `check` no CI barra PRs acima dos limites.

## Riscos e limitações

| Risco | Efeito | Mitigação |
|---|---|---|
| Falsos positivos semânticos (boilerplate do Flutter) | Relatório ignorado | Limiar por linguagem, nomes excluídos, `ignore_cluster`, calibração |
| Gramática Dart incompleta para recursos recentes | Unidades perdidas ou cortadas | Medir a taxa de erro de parse, comparar com o orchard, pular arquivos com erro |
| cargo-shear não vê uso dentro de macros sem `--expand` (nightly) | Falso "sem uso" | Lista `ignored` no `Cargo.toml` e aviso no relatório |
| dart_code_linter é fork comunitário do DCM (pago desde 2023) | Pode deixar de ser mantido | Isolado em `collectors/dart_linter.rs` |
| Complexidade do scc é estimada (contagem de desvios) | Comparar linguagens engana | Só ranking dentro da linguagem e tendência |
| Primeiro snapshot lento | Minutos na primeira vez | Cache por hash; tools leem o resultado anterior |
| Métrica virar meta | Refatorações para "ficar verde" | Números são sinal; a decisão é humana |

## Referências

scc (github.com/boyter/scc); jscpd v5 (motor em Rust); cpd-semantic (modo
`--semantic` experimental do jscpd); slopo (duplicação semântica com embeddings,
sem Dart); cargo-shear; dart_code_linter (pub.dev); rmcp (docs.rs/rmcp);
tree-sitter-dart e tree-sitter-dart-orchard; Ollama (API `/api/embed`);
CodeRankEmbed, jina-code-embeddings, nomic-embed-code.
