# P08 — Histórico em SQLite: `snapshot`, `trend` e a variação no `health_summary`

## Objetivo

Guardar as métricas ligadas ao commit para ver a evolução. Tools `snapshot` e
`trend`; o `health_summary` passa a mostrar a variação desde o último snapshot.

## Dependência

```toml
rusqlite = { version = "0.43", features = ["bundled"] }
```

## Banco (`src/store/`)

Arquivo `<raiz>/.code-health/health.db`. `store/mod.rs` com `Store::open(root)`, que cria
as tabelas e aplica migrações por `PRAGMA user_version`. **Todas** as tabelas da
especificação nascem já aqui (as de unidades e clusters ficam vazias até o P10/P13):

```sql
CREATE TABLE snapshots (id INTEGER PRIMARY KEY, ts TEXT NOT NULL, commit_sha TEXT, branch TEXT, label TEXT, dirty INTEGER NOT NULL);
CREATE TABLE metrics (snapshot_id INTEGER NOT NULL REFERENCES snapshots(id), scope TEXT NOT NULL, scope_name TEXT NOT NULL, key TEXT NOT NULL, value REAL NOT NULL,
                      PRIMARY KEY (snapshot_id, scope, scope_name, key));
CREATE TABLE units (hash TEXT NOT NULL, lang TEXT NOT NULL, path TEXT NOT NULL, name TEXT, kind TEXT NOT NULL, start_line INTEGER, end_line INTEGER, loc INTEGER, ast_nodes INTEGER,
                    signature TEXT, PRIMARY KEY (hash, path, start_line));
CREATE TABLE embeddings (hash TEXT NOT NULL, model TEXT NOT NULL, dim INTEGER NOT NULL, vector BLOB NOT NULL, PRIMARY KEY (hash, model));
CREATE TABLE clusters (id INTEGER PRIMARY KEY, snapshot_id INTEGER, members_key TEXT NOT NULL, similarity REAL, status TEXT NOT NULL DEFAULT 'aberto', reason TEXT, created TEXT);
CREATE TABLE cluster_members (cluster_id INTEGER NOT NULL REFERENCES clusters(id), unit_hash TEXT NOT NULL, path TEXT NOT NULL, start_line INTEGER);
CREATE TABLE file_hashes (path TEXT PRIMARY KEY, hash TEXT NOT NULL, mtime INTEGER, size INTEGER);  -- P10
```

(`commit` é palavra reservada em SQL; por isso `commit_sha`. `units.kind` e
`signature` a mais que a especificação: o P10 precisa deles.) WAL ligado
(`PRAGMA journal_mode=WAL`), `busy_timeout` de 5 s.

## Chaves de métrica

Escopos: `repo` (nome `.`), `lang` (`dart`, `rust`…), `package` (nome do pacote/crate),
`file` (caminho). Chaves:

| key | escopos | origem |
|---|---|---|
| `files`, `code`, `comment`, `blank`, `complexity` | repo, lang, package, file | scc |
| `dup_pct`, `dup_pairs`, `dup_lines` | repo | jscpd |
| `lints`, `lints.<regra>` | repo | clippy + dart analyze (só as 30 regras mais frequentes, para não inchar) |
| `dead_items` | repo | shear + dart_code_linter |
| `fn_max_lines`, `fns_over_limit` | repo, lang | P10 (deixe preparado) |
| `clusters_open` | repo | P13 |

Métricas por `file` só para `code` e `complexity` (o `trend` com `scope=file` usa).

## Tool `snapshot` (teto 200 tokens)

Parâmetros: `label: Option<String>`, `refresh: Option<bool>` (padrão **true** aqui: o
snapshot é onde os coletores lentos rodam). Roda todos os coletores (com os avisos dos
que faltarem), grava numa transação e devolve:

```
snapshot #12 gravado · a1b2c3d (main, sujo) · "antes da refatoração" · 41 s
avisos: dart_code_linter não disponível
```

Se o último snapshot tem o mesmo `commit_sha`, não está sujo e não tem rótulo novo,
devolve `nada mudou desde o snapshot #11` sem gravar.

CLI: `code-health snapshot [--label x]`.

## Tool `trend` (teto 500 tokens)

Parâmetros: `metric: String` (ex. `code`, `dup_pct`, `lints`), `scope: Option<String>`
(padrão `repo`), `scope_name: Option<String>`, `last_n: Option<usize>` (padrão 10).
Texto:

```
code (repo) — últimos 5 snapshots
#8  2026-11-20 a1b2c3d   96.120
#9  2026-11-27 b2c3d4e   97.004   +0,9%
...
#12 2026-12-04 e5f6a7b   99.310   +1,2%    total: +3,3%
```

Métrica desconhecida: lista as chaves que existem.

## `health_summary`

Com um snapshot anterior, cada total ganha a variação (`98.431 código (+2,4% desde #11,
há 3 dias)`). "Anterior" = o snapshot mais recente cujo commit **é ancestral** de HEAD
(`git merge-base --is-ancestor`); se nenhum for, o mais recente. Sem snapshot:
`Sem snapshot anterior; rode snapshot para começar o histórico`.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. Teste de migração: abrir duas vezes não falha; `user_version` correto; banco aberto por
   duas conexões ao mesmo tempo não dá `database is locked` em operações curtas.
3. Teste no `mini` com git: snapshot no commit 1, um commit que acrescenta 50 linhas de
   Rust, snapshot no commit 2 → `trend metric=code` mostra os dois com a variação certa
   e `health_summary` mostra `+` na linha de totais. Um terceiro `snapshot` sem mudança
   devolve `nada mudou`.
4. O critério de pronto da fase 3 da especificação: dois snapshots em commits diferentes
   mostram a variação no `health_summary`.
5. Medição real no `zywny-aprendizado`: tempo do primeiro `snapshot` e tamanho do
   `health.db` (anote). `git status` do repositório não muda (o `.code-health/` se ignora
   pelo próprio `.gitignore`).
6. `docs/notas/P08.md`; commit `P08: ...`.
