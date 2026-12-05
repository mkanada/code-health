# P03 — Servidor MCP mínimo e orçamento de tokens

## Objetivo

`code-health serve` vira um servidor MCP de verdade por stdio, com uma tool de teste
(`ping`), o mecanismo comum que toda tool usa (parâmetros `path`/`top_n`, orçamento de
tokens, avisos) e um teste ponta a ponta que fala JSON-RPC com o binário.

## Dependências novas

```toml
rmcp = { version = "3", features = ["server", "macros", "transport-io"] }
schemars = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "io-std", "process", "time"] }
```

**Antes de escrever o servidor**, abra o código do `rmcp` da versão do `Cargo.lock`
(`~/.cargo/registry/src/*/rmcp-3.*/`) e os exemplos dele (`examples/servers/` no
repositório do SDK: github.com/modelcontextprotocol/rust-sdk, na *tag* da mesma
versão). Confirme os nomes reais de: a macro do roteador (`#[tool_router]`), a da tool
(`#[tool(description = ...)]`), a do handler (`#[tool_handler]`), o tipo dos
parâmetros (`Parameters<T>`), o tipo de retorno (`CallToolResult`, `Content::text`), o
`ServerHandler::get_info` e como servir por stdio (`.serve(stdio())` e `.waiting()`).
Se algo diferir do que está aqui, siga o código do SDK e anote.

## Desenho

```
src/mcp/mod.rs      # pub async fn serve(root: Root, config: Config) -> anyhow::Result<()>
src/mcp/server.rs   # struct CodeHealth { ctx: Arc<Ctx> } + #[tool_router] + ServerHandler
src/mcp/params.rs   # structs de parâmetros (serde + schemars)
src/budget.rs       # orçamento de tokens (sem dependência de rmcp)
src/report/mod.rs   # ToolText: o texto montado por linhas, com cortes
```

- `Ctx` guarda `Root`, `Config` e (depois) o acesso ao banco. As tools chamam funções
  **síncronas** da biblioteca dentro de `tokio::task::spawn_blocking` (os coletores
  rodam processos e são lentos; não bloqueie o runtime).
- `get_info`: nome `code-health`, versão do `CARGO_PKG_VERSION`, capacidade de tools e
  `instructions` em português, curta (3 a 5 linhas), dizendo para que serve e que
  `review_changes` é para rodar antes de encerrar uma tarefa.
- **Cada tool é uma função da biblioteca** `fn tool_xxx(ctx: &Ctx, p: XxxParams) ->
  ToolText`, e a tool MCP só a envolve. O `report <tool>` da CLI (P04) chama a mesma
  função. Assim a CLI e o MCP dão o mesmo texto.

## Parâmetros comuns

```rust
#[derive(Deserialize, JsonSchema)]
pub struct Common {
    /// Caminho relativo à raiz do repositório. Padrão: a raiz.
    pub path: Option<String>,
    /// Quantos itens por lista. Padrão: 10 (config general.top_n).
    pub top_n: Option<usize>,
}
```

Cada tool tem sua struct com `#[serde(flatten)] common: Common` (confirme que o
`schemars` gera o schema achatado; se não, repita os dois campos). As descrições
(`///`) viram a documentação que o Claude lê: escreva-as em português, curtas e
precisas, dizendo o padrão.

## Orçamento de tokens (`budget.rs`)

- `estimate_tokens(s: &str) -> usize = ceil(chars / 3)` (estimativa conservadora para
  texto com código e acentos; não use tokenizador).
- `ToolText` monta o texto em blocos: cabeçalho, seções, cada seção com uma lista de
  linhas. `render(limit_tokens)`:
  1. Se tudo cabe, devolve tudo.
  2. Senão, corta **do fim de cada lista** (a lista mais longa primeiro), item a item,
     até caber, e põe no fim de cada lista cortada a linha
     `+N itens; peça top_n maior`. Cabeçalho e avisos nunca são cortados.
  3. Se nem o cabeçalho cabe (não deveria), corta no limite e termina com `…`.
- Avisos (`aviso: jscpd não disponível (...)`) ficam numa seção própria, no fim, nunca
  cortada.
- Formato do texto: linhas simples, sem tabelas Markdown (gastam tokens). Ex.:
  ```
  code-health · zywny-comum @ a1b2c3d (sujo: 3 arquivos)
  Maiores arquivos (linhas de código):
  1. lib/practice/practice_controller.dart  1.842
  ```

## Tool `ping`

Parâmetros: `Common`. Devolve `code-health <versão> · raiz <nome do diretório> ·
path <resolvido>`. Serve para o teste ponta a ponta e para o usuário conferir o
registro. Fica no produto final.

## Erros

- `path` fora da raiz → **resultado de tool com `is_error: true`** e a mensagem; não erro
  de protocolo.
- Pânico dentro de uma tool não derruba o servidor: `spawn_blocking` devolve `JoinError`;
  converta em resultado com erro e registre no log.

## Teste ponta a ponta (`tests/mcp_e2e.rs`)

Sobe `target/debug/code-health serve --root <mini copiado>` com `Command`, stdin e
stdout em pipe, e conversa em JSON-RPC (uma mensagem por linha):

1. `initialize` (protocolVersion que o `rmcp` da versão anuncia; confira no código dele),
   lê a resposta, envia `notifications/initialized`.
2. `tools/list` → contém `ping`, com `inputSchema` tendo `path` e `top_n`.
3. `tools/call` `ping` → texto com `code-health`.
4. `tools/call` `ping` com `path: "../.."` → `isError: true`.
5. Fecha o stdin → o processo sai com 0 em menos de 2 s.
6. **Toda linha do stdout é JSON válido** com `"jsonrpc":"2.0"` (prova de que nenhum log
   vazou para o stdout). Rode este teste com `CODE_HEALTH_LOG=debug` para forçar logs.

## Critérios de sucesso

1. Portão de qualidade limpo.
2. O teste ponta a ponta passa, inclusive o item 6 com logs em `debug`.
3. Testes de `budget`: texto que cabe volta igual; texto com 3 listas de 200 itens e
   limite de 1.000 tokens volta com `estimate_tokens <= 1000`, cada lista cortada
   termina com `+N itens; peça top_n maior` com o N certo, e os avisos estão inteiros.
4. Conferência manual (anote nas notas): com o MCP Inspector
   (`npx @modelcontextprotocol/inspector target/debug/code-health serve`), ou um
   `claude mcp add --scope local code-health-dev -- <caminho>/target/debug/code-health serve`
   numa sessão nova do Claude Code, a tool `ping` aparece e responde. Remova o registro
   local depois (`claude mcp remove code-health-dev`).
5. `docs/notas/P03.md` com os nomes reais das macros e tipos do `rmcp` usados (os passos
   seguintes copiam dali) e o `protocolVersion`; commit `P03: ...`.
