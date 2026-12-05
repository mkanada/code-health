# P15 — Instalação, registro no Claude Code, hook `Stop` e CI

## Objetivo

Deixar o `code-health` pronto para uso: instalado no `PATH`, registrado no Claude Code
no escopo do usuário, com o trecho de instruções para o `CLAUDE.md`, o hook `Stop` e um
exemplo de CI. Este passo escreve mais documentação do que código.

**O que mexe na configuração do usuário ou de outros repositórios (registro do MCP,
hook, `CLAUDE.md`, CI) é proposto ao operador e só aplicado com a autorização dele.**

## 1. Instalação

```sh
cargo install --path ~/IdeaProjects/code-health --locked
code-health --version
```

Escreva o `README.md` da raiz do projeto: o que é, requisitos (as ferramentas do P01,
com os comandos de instalação), instalação, as 12 tools com uma linha cada, o
`code-health.toml` comentado, os comandos de linha de comando e a seção de problemas
comuns (Ollama fora, dart_code_linter ausente, `.code-health/` grande: como limpar).

## 2. Registro no Claude Code

Escopo do usuário (vale em todo projeto; cada sessão analisa o diretório em que abriu):

```sh
claude mcp add --scope user code-health -- code-health serve
claude mcp list
```

Confira a sintaxe atual com `claude mcp add --help`. Observação para o README: um
servidor novo só aparece numa **sessão nova** do Claude Code (ou ao reconectar pelo
`/mcp`, se a versão permitir); a linha de comando (`code-health report ...`,
`code-health check`) funciona sem isso.

Alternativa por projeto, compartilhada pelo git (`.mcp.json` na raiz do projeto):

```json
{ "mcpServers": { "code-health": { "command": "code-health", "args": ["serve"] } } }
```

## 3. Trecho para o `CLAUDE.md` de um projeto

Gere em `docs/claude-md-trecho.md` (para o operador colar), curto:

```markdown
## Saúde do código (code-health)

O servidor MCP `code-health` mede este repositório sem ler o código inteiro.
- Antes de encerrar uma tarefa que mexeu em código, chame `review_changes` e resolva
  os alertas (ou justifique com `// code-health: ignore <tipo>`).
- Antes de escrever uma função nova parecida com algo que já existe, chame
  `duplicates_semantic` com `scope=changed`.
- Para escolher o que refatorar: `hotspots` e `largest_units`. Para ver um cluster:
  `cluster_detail`; para descartar um falso positivo: `ignore_cluster` com o motivo.
- Os números são sinal, não meta: não refatore só para "ficar verde".
```

## 4. Hook `Stop`

Exemplo em `docs/hook-stop.md`, para `.claude/settings.json` de um projeto (confira o
formato atual na documentação de hooks do Claude Code):

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "code-health check --base main --hook --quiet", "timeout": 60 } ] }
    ]
  }
}
```

Explique: código 2 devolve o stderr ao Claude, que tem de tratar os alertas antes de
encerrar; o `--hook` impede o laço (P14).

## 5. CI

Exemplo em `docs/ci.md` (GitHub Actions), com o cuidado de que o runner precisa do
`scc`, do `jscpd` e do Dart/Rust; a parte semântica fica **desligada** no CI (não há
Ollama), por `CODE_HEALTH_SEMANTIC=0` (implemente essa variável: sobrescreve
`semantic.enabled`). O job roda `code-health check --base origin/main` e falha com
código 2. `fetch-depth: 0` no checkout (o `merge-base` precisa do histórico).

## 6. Conferência final

Num projeto real, com a autorização do operador para o registro:

1. Sessão nova do Claude Code no `zywny-aprendizado`: `/mcp` mostra o `code-health`
   conectado com as 12 tools (mais o `ping`).
2. Pedir ao Claude "resuma a saúde do código" → ele chama `health_summary`.
3. Numa **cópia** do repositório, com o hook configurado, pedir uma tarefa que duplica
   uma função existente → o hook barra, o Claude vê o alerta e o resolve.

## Critérios de sucesso

1. Portão de qualidade limpo; `cargo install --path . --locked` funciona e
   `code-health --version` responde de um diretório qualquer.
2. `README.md`, `docs/claude-md-trecho.md`, `docs/hook-stop.md` e `docs/ci.md` escritos e
   conferidos contra a ajuda atual do `claude` (`claude mcp --help`) e a documentação de
   hooks.
3. `CODE_HEALTH_SEMANTIC=0` desliga a semântica (teste).
4. Os três itens da conferência final feitos e anotados (com a saída do `/mcp` e o texto
   do alerta que barrou a tarefa). Este é o critério de pronto da fase 6 da
   especificação no uso real.
5. As 12 tools da especificação existem e respondem dentro dos tetos no
   `zywny-aprendizado` (uma tabela nas notas: tool, tempo, tokens estimados).
6. `docs/notas/P15.md` com as pendências que sobraram (HNSW, avaliação contínua dos
   falsos positivos, outras linguagens); commit `P15: ...`.
