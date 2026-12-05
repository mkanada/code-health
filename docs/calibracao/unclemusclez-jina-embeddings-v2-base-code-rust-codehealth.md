# Calibração semântica

Modelo: `unclemusclez/jina-embeddings-v2-base-code`
Linguagem: `rust`
Semente: `20261205` (mesma semente, mesmo arquivo)
Gerado em: 2026-12-05T09:46:40+00:00 · origem: `/home/mauricio/IdeaProjects/code-health`
Candidatos ≥ 0,85 por faixa: 2 em [0,97; 1] · 3 em [0,94; 0,97) · 10 em [0,90; 0,94) · 20 em [0,85; 0,90)
Cotas: 5 · 5 · 5 · 5
Notas:
- faixa [0,97; 1]: 2 pares (cota 5; faltaram 3)
- faixa [0,94; 0,97): 3 pares (cota 5; faltaram 2)
- faixa [0,97; 1] completada com par da faixa [0,90; 0,94)
- faixa [0,97; 1] completada com par da faixa [0,90; 0,94)
- faixa [0,97; 1] completada com par da faixa [0,90; 0,94)
- faixa [0,97; 1] completada com par da faixa [0,90; 0,94)
- faixa [0,97; 1] completada com par da faixa [0,90; 0,94)

Como rotular: troque `rótulo: ?` por `rótulo: dup` (duplicação de
verdade, vale refatorar), `rótulo: parecido` (semelhante, mas não vale
unificar) ou `rótulo: não`. `?` conta como sem resposta e sai do cálculo.
Não olhe a similaridade (ela está oculta nos comentários HTML no fim de
cada seção).

## Par 1
rótulo: ?
A: src/collectors/cache.rs:154 · head_atual · `pub fn head_atual(root: &Root) -> String`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) . unwrap_or_default ( ) }
```
B: src/mcp/server.rs:2245 · git_sujos · `fn git_sujos(root: &Root) -> usize`
```rust
{ runner :: run_tool ( " git " , & [ " status " , " --porcelain " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . lines ( ) . filter ( | l | ! l . trim ( ) . is_empty ( ) ) . count ( ) ) . unwrap_or ( 0 ) }
```
<!-- sim=0.9075 a=f8cca028cef37898a30a416072fac96d19ecbeb90240d76489799ae890764826 b=2034e536ff56a9c087d1c1efe98dd9b3ad0b2cdfd300b37d21e739f73cd4b693 -->

## Par 2
rótulo: ?
A: src/collectors/dart_analyze.rs:48 · collect_lento · `pub fn collect_lento( root: &Root, pacote: &Path, cfg: &Config, dart_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<DartOutcome>, CollectError>`
```rust
{ let rel = root . rel ( pacote ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < DartReport > ( root , " dart_analyze " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " dart_analyze " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : DartOutcome { report : DartReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } , aviso_stale , } ) ; } let inicio = std :: time :: Instant :: now ( ) ; let head = cache :: head_atual ( root ) ; let worktree = cache :: worktree_atual ( root ) ; let mut saida = correr ( root , pacote , cfg , dart_bin ) ? ; saida . report . hits = filtrar_excluidos ( saida . report . hits , & cfg . general . exclude ) ; if let Err ( e ) = cache :: gravar ( root , " dart_analyze " , & chave , & params , & head , & worktree , inicio . elapsed ( ) . as_millis ( ) as u64 , & saida . report , ) { tracing :: warn ! ( " cache do dart_analyze não gravado: {e:#} " ) ; } Ok ( cache :: DadoLento { dados : saida , aviso_stale : None , } ) }
```
B: src/collectors/dart_linter.rs:206 · lento · `fn lento<T>( root: &Root, pacote: &Path, cfg: &Config, coletor: &str, refresh: bool, rodar: impl FnOnce(&Root, &Path, &Config) -> Result<T, CollectError>, refil`
```rust
{ let rel = root . rel ( pacote ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < T > ( root , coletor , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( coletor , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : refiltrar ( leitura . dados , & cfg . general . exclude ) , aviso_stale , } ) ; } let inicio = std :: time :: Instant :: now ( ) ; let head = cache :: head_atual ( root ) ; let worktree = cache :: worktree_atual ( root ) ; let dados = rodar ( root , pacote , cfg ) ? ; if let Err ( e ) = cache :: gravar ( root , coletor , & chave , & params , & head , & worktree , inicio . elapsed ( ) . as_millis ( ) as u64 , & dados , ) { tracing :: warn ! ( " cache do {coletor} não gravado: {e:#} " ) ; } Ok ( cache :: DadoLento { dados , aviso_stale : None , } ) }
```
<!-- sim=0.9001 a=f6b657ae5d1c8b2cec54b42d6ad2353650f4edfc99d312bc603fa5ab3bfc5fc8 b=6f3f28fab303d6c0908c00085761a4fc343267f2f413868c6624cc52a8a5059d -->

## Par 3
rótulo: ?
A: src/collectors/clippy.rs:295 · nome_do_crate · `fn nome_do_crate(workspace: &Path) -> String`
```rust
{ if let Ok ( texto ) = std :: fs :: read_to_string ( workspace . join ( " Cargo.toml " ) ) && let Ok ( valor ) = toml :: from_str :: < toml :: Value > ( & texto ) && let Some ( nome ) = valor . get ( " package " ) . and_then ( | p | p . get ( " name " ) ) . and_then ( | n | n . as_str ( ) ) { return nome . to_string ( ) ; } workspace . file_name ( ) . and_then ( | n | n . to_str ( ) ) . unwrap_or ( " ? " ) . to_string ( ) }
```
B: src/collectors/rust_ws.rs:56 · tem_workspace · `fn tem_workspace(dir: &Path) -> bool`
```rust
{ let Ok ( texto ) = std :: fs :: read_to_string ( dir . join ( " Cargo.toml " ) ) else { return false ; } ; let Ok ( valor ) : Result < toml :: Value , _ > = toml :: from_str ( & texto ) else { return false ; } ; valor . get ( " workspace " ) . is_some ( ) }
```
<!-- sim=0.8542 a=0a48ef279fb64a096b94184b1d1abd3521d6ea653a377fb0d5916c36004b662f b=7b17b8d97366495c7fbff5d0e2255d53a6452f282be7790525b02a5aa0f37f0a -->

## Par 4
rótulo: ?
A: src/collectors/shear.rs:83 · collect_with_bin · `pub fn collect_with_bin( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, ) -> Result<ShearReport, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) && leitura . frescor . is_fresh ( ) { return Ok ( ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } ) ; } correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) }
```
B: src/collectors/shear.rs:104 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ShearReport>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " shear " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.9377 a=7b3c2edb66b7b609d75d6c455f2fa5b4099f5eecc90107f28604b5723dafc932 b=4d03ae26400dac855e1f8af757dba032219887b1e454b560845f3d5620f7218b -->

## Par 5
rótulo: ?
A: src/units/dart.rs:138 · nome_simples · `fn nome_simples(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ if let Some ( nome ) = sig . child_by_field_name ( " name " ) { return Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) ; } None }
```
B: src/units/rust.rs:106 · nome_de · `fn nome_de(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; if nome . kind ( ) != " identifier " { return None ; } Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
<!-- sim=0.9129 a=1b01b39b28770cb1fc18d10835e81f02a6a0748d3bf4cffac1d659a88096cd92 b=9a29a5201f0ff5fadca92243584e2de91bde9878778b482e2f381f70df256088 -->

## Par 6
rótulo: ?
A: src/collectors/clippy.rs:169 · correr_e_gravar · `fn correr_e_gravar( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, params: &serde_json::Value, chave: &str, ) -> Result<ClippyOutcome, CollectErr`
```rust
{ let inicio = std :: time :: Instant :: now ( ) ; let head = cache :: head_atual ( root ) ; let worktree = cache :: worktree_atual ( root ) ; let saida = correr_fresco ( root , workspace , cfg , cargo_bin ) ? ; if let Err ( e ) = cache :: gravar ( root , " clippy " , chave , params , & head , & worktree , inicio . elapsed ( ) . as_millis ( ) as u64 , & saida . report , ) { tracing :: warn ! ( " cache do clippy não gravado: {e:#} " ) ; } Ok ( saida ) }
```
B: src/collectors/shear.rs:134 · correr_e_gravar · `fn correr_e_gravar( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, params: &serde_json::Value, chave: &str, ) -> Result<ShearReport, CollectError`
```rust
{ let inicio = std :: time :: Instant :: now ( ) ; let head = cache :: head_atual ( root ) ; let worktree = cache :: worktree_atual ( root ) ; let relatorio = correr_fresco ( root , workspace , cfg , shear_bin ) ? ; if let Err ( e ) = cache :: gravar ( root , " shear " , chave , params , & head , & worktree , inicio . elapsed ( ) . as_millis ( ) as u64 , & relatorio , ) { tracing :: warn ! ( " cache do shear não gravado: {e:#} " ) ; } Ok ( relatorio ) }
```
<!-- sim=0.9139 a=660f789c5b4f71b8e005f2af1e0cdef4543c753b6c0cfe777c0037e3f1b99570 b=31457a564a9b1d5a31874e14a3be961004e65c2e895f393fb71c8ea3ad902c77 -->

## Par 7
rótulo: ?
A: src/mcp/server.rs:2215 · git_head · `fn git_head(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
B: src/mcp/server.rs:2230 · git_branch · `fn git_branch(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " --abbrev-ref " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
<!-- sim=0.9903 a=c9bfffe2f4e9eba3005f49e73e61989c04eae74e9f5294d8a393a5ec790e1b58 b=da28cce17ceae311a2e515b17776076cfc50a6cdded99437f639c3b93593d34a -->

## Par 8
rótulo: ?
A: src/units/dart.rs:92 · nome_do_tipo · `fn nome_do_tipo(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
B: src/units/rust.rs:106 · nome_de · `fn nome_de(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; if nome . kind ( ) != " identifier " { return None ; } Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
<!-- sim=0.9531 a=3973928ec245a4b86bf5bd20bd3c9fb15f8ce9c473659af02e69d5d2394d48a4 b=9a29a5201f0ff5fadca92243584e2de91bde9878778b482e2f381f70df256088 -->

## Par 9
rótulo: ?
A: src/report/mod.rs:28 · ToolText.new · `pub fn new(cabecalho: impl Into<String>) -> Self`
```rust
{ Self { cabecalho : cabecalho . into ( ) , secoes : Vec :: new ( ) , avisos : Vec :: new ( ) , erro : false , } }
```
B: src/report/mod.rs:39 · ToolText.error · `pub fn error(mensagem: impl Into<String>) -> Self`
```rust
{ Self { cabecalho : mensagem . into ( ) , secoes : Vec :: new ( ) , avisos : Vec :: new ( ) , erro : true , } }
```
<!-- sim=0.9344 a=755a0df08ab67b74dfaa09720fcbaee877f3565a85f11070404b95d58737671c b=5010979138595e28a9ac3dcb38b31eb9bf3d82d6f0ca398b0e9634b5a1b07ecb -->

## Par 10
rótulo: ?
A: src/main.rs:598 · fmt_milhar · `fn fmt_milhar(n: usize) -> String`
```rust
{ let s = n . to_string ( ) ; let mut saida = String :: new ( ) ; for ( i , c ) in s . chars ( ) . rev ( ) . enumerate ( ) { if i > 0 && i % 3 == 0 { saida . push ( '.' ) ; } saida . push ( c ) ; } saida . chars ( ) . rev ( ) . collect ( ) }
```
B: src/report/mod.rs:141 · fmt_br · `pub fn fmt_br(n: u64) -> String`
```rust
{ let digitos = n . to_string ( ) ; let mut saida = String :: with_capacity ( digitos . len ( ) + digitos . len ( ) / 3 ) ; let resto = digitos . len ( ) % 3 ; for ( i , c ) in digitos . chars ( ) . enumerate ( ) { if i > 0 && ( i as isize - resto as isize ) % 3 == 0 { saida . push ( '.' ) ; } saida . push ( c ) ; } saida }
```
<!-- sim=0.9014 a=ad3e06599e9f8e0f5240376a66e7dc55b660e3dab505f0f691da2ead333fc1a0 b=06f7e39f2778d64fa30665eaffc286c127af2da4afa1fdcba9a1d4971ec7786e -->

## Par 11
rótulo: ?
A: src/collectors/dart_linter.rs:206 · lento · `fn lento<T>( root: &Root, pacote: &Path, cfg: &Config, coletor: &str, refresh: bool, rodar: impl FnOnce(&Root, &Path, &Config) -> Result<T, CollectError>, refil`
```rust
{ let rel = root . rel ( pacote ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < T > ( root , coletor , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( coletor , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : refiltrar ( leitura . dados , & cfg . general . exclude ) , aviso_stale , } ) ; } let inicio = std :: time :: Instant :: now ( ) ; let head = cache :: head_atual ( root ) ; let worktree = cache :: worktree_atual ( root ) ; let dados = rodar ( root , pacote , cfg ) ? ; if let Err ( e ) = cache :: gravar ( root , coletor , & chave , & params , & head , & worktree , inicio . elapsed ( ) . as_millis ( ) as u64 , & dados , ) { tracing :: warn ! ( " cache do {coletor} não gravado: {e:#} " ) ; } Ok ( cache :: DadoLento { dados , aviso_stale : None , } ) }
```
B: src/collectors/shear.rs:104 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ShearReport>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " shear " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.8530 a=6f3f28fab303d6c0908c00085761a4fc343267f2f413868c6624cc52a8a5059d b=4d03ae26400dac855e1f8af757dba032219887b1e454b560845f3d5620f7218b -->

## Par 12
rótulo: ?
A: src/units/dart.rs:57 · brutas · `pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta>`
```rust
{ let mut saida = Vec :: new ( ) ; let mut pilha : Vec < ( tree_sitter :: Node < ' _ > , Option < String > ) > = vec ! [ ( * raiz , None ) ] ; while let Some ( ( no , tipo ) ) = pilha . pop ( ) { let tipo_filho = if eh_tipo ( no . kind ( ) ) { nome_do_tipo ( & no , texto ) . or ( tipo ) } else { tipo } ; if let Some ( kind ) = classifica ( no . kind ( ) ) && ! no . has_error ( ) { let nome = nome_de ( & no , texto , kind , tipo_filho . as_deref ( ) ) ; let corpo = if kind == UnitKind :: Block { Some ( no ) } else { corpo_de ( & no ) } ; if let Some ( corpo ) = corpo { let unidade = monta_bruta ( & no , texto , kind , nome , corpo ) ; saida . push ( unidade ) ; } } let mut cursor = no . walk ( ) ; for filho in no . children ( & mut cursor ) { pilha . push ( ( filho , tipo_filho . clone ( ) ) ) ; } } saida }
```
B: src/units/rust.rs:31 · brutas · `pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta>`
```rust
{ let mut saida = Vec :: new ( ) ; let mut pilha : Vec < ( tree_sitter :: Node < ' _ > , Option < String > , bool ) > = vec ! [ ( * raiz , None , false ) ] ; while let Some ( ( no , tipo_impl , em_teste ) ) = pilha . pop ( ) { let ( tipo_impl_filho , em_teste_filho ) = atualiza_contexto ( & no , texto , tipo_impl , em_teste ) ; if let Some ( mut tipo ) = classifica ( no . kind ( ) ) && ! no . has_error ( ) { let mut nome = nome_de ( & no , texto ) ; if tipo == UnitKind :: Function && tipo_impl_filho . is_some ( ) { tipo = UnitKind :: Method ; if let Some ( n ) = nome { nome = Some ( format ! ( " {}.{} " , tipo_impl_filho . clone ( ) . unwrap ( ) , n ) ) ; } } let corpo = if tipo == UnitKind :: Block { Some ( no ) } else { corpo_de ( & no ) } ; if let Some ( corpo ) = corpo { let unidade = monta_bruta ( & no , texto , tipo , nome , corpo , em_teste_filho ) ; saida . push ( unidade ) ; } } let mut cursor = no . walk ( ) ; for filho in no . children ( & mut cursor ) { pilha . push ( ( filho , tipo_impl_filho . clone ( ) , em_teste_filho ) ) ; } } saida }
```
<!-- sim=0.9679 a=b94a986f4815d5da99aaf33201368bda328d35bc169bc6373c5a3ebafbae81ea b=04188f4a5a2c7d3fcc3a88f4841bc2874ce1cd50a11c2d5057d7a3f31309c2ac -->

## Par 13
rótulo: ?
A: src/mcp/server.rs:2215 · git_head · `fn git_head(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
B: src/mcp/server.rs:2245 · git_sujos · `fn git_sujos(root: &Root) -> usize`
```rust
{ runner :: run_tool ( " git " , & [ " status " , " --porcelain " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . lines ( ) . filter ( | l | ! l . trim ( ) . is_empty ( ) ) . count ( ) ) . unwrap_or ( 0 ) }
```
<!-- sim=0.9114 a=c9bfffe2f4e9eba3005f49e73e61989c04eae74e9f5294d8a393a5ec790e1b58 b=2034e536ff56a9c087d1c1efe98dd9b3ad0b2cdfd300b37d21e739f73cd4b693 -->

## Par 14
rótulo: ?
A: src/collectors/clippy.rs:136 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ClippyOutcome>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " clippy " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
B: src/collectors/shear.rs:104 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ShearReport>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " shear " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.9017 a=957615c5176925a90ac0c355063c440b755f31c51b9cf62f83b1580ed5680022 b=4d03ae26400dac855e1f8af757dba032219887b1e454b560845f3d5620f7218b -->

## Par 15
rótulo: ?
A: src/units/dart.rs:92 · nome_do_tipo · `fn nome_do_tipo(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
B: src/units/dart.rs:138 · nome_simples · `fn nome_simples(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ if let Some ( nome ) = sig . child_by_field_name ( " name " ) { return Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) ; } None }
```
<!-- sim=0.9034 a=3973928ec245a4b86bf5bd20bd3c9fb15f8ce9c473659af02e69d5d2394d48a4 b=1b01b39b28770cb1fc18d10835e81f02a6a0748d3bf4cffac1d659a88096cd92 -->

## Par 16
rótulo: ?
A: src/mcp/server.rs:112 · CodeHealth.health_summary · `pub async fn health_summary(&self, params: Parameters<HealthSummaryParams>) -> CallToolResult`
```rust
{ let ctx = self . ctx . clone ( ) ; let pedido = params . 0 ; let saida = tokio :: task :: spawn_blocking ( move | | tool_health_summary ( & ctx , & pedido ) ) . await ; match saida { Ok ( texto ) => { let corpo = texto . render ( HEALTH_SUMMARY_BUDGET_TOKENS ) ; if texto . is_error ( ) { CallToolResult :: error ( vec ! [ ContentBlock :: text ( corpo ) ] ) } else { CallToolResult :: success ( vec ! [ ContentBlock :: text ( corpo ) ] ) } } Err ( e ) => { tracing :: error ! ( " pânico em health_summary: {e} " ) ; CallToolResult :: error ( vec ! [ ContentBlock :: text ( format ! ( " erro interno em health_summary: {e} " ) ) ] ) } } }
```
B: src/mcp/server.rs:225 · CodeHealth.lint_summary · `pub async fn lint_summary(&self, params: Parameters<LintSummaryParams>) -> CallToolResult`
```rust
{ let ctx = self . ctx . clone ( ) ; let pedido = params . 0 ; let saida = tokio :: task :: spawn_blocking ( move | | tool_lint_summary ( & ctx , & pedido ) ) . await ; match saida { Ok ( texto ) => { let corpo = texto . render ( LINT_SUMMARY_BUDGET_TOKENS ) ; if texto . is_error ( ) { CallToolResult :: error ( vec ! [ ContentBlock :: text ( corpo ) ] ) } else { CallToolResult :: success ( vec ! [ ContentBlock :: text ( corpo ) ] ) } } Err ( e ) => { tracing :: error ! ( " pânico em lint_summary: {e} " ) ; CallToolResult :: error ( vec ! [ ContentBlock :: text ( format ! ( " erro interno em lint_summary: {e} " ) ) ] ) } } }
```
<!-- sim=0.8664 a=5afc0abad7c73395f9adbf1f483c2f5361627983d234306a573406ce521ec96f b=5c25d61905512f07be4bdab963ba6097be7e2113aa63039e2511d5016e3eb6b6 -->

## Par 17
rótulo: ?
A: src/units/dart.rs:26 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_declaration " | " local_function_declaration " => Some ( UnitKind :: Function ) , " method_declaration " => Some ( UnitKind :: Method ) , " function_expression " => Some ( UnitKind :: Closure ) , " if_statement " | " switch_statement " | " switch_expression " | " for_statement " | " while_statement " | " do_statement " => Some ( UnitKind :: Block ) , _ => None , } }
```
B: src/units/rust.rs:16 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_item " => Some ( UnitKind :: Function ) , " closure_expression " => Some ( UnitKind :: Closure ) , " if_expression " | " match_expression " | " for_expression " | " while_expression " | " loop_expression " => Some ( UnitKind :: Block ) , _ => None , } }
```
<!-- sim=0.8941 a=ef176855a679d1237f5d5a2b7b6b2ab9834ac5bb2c406799a9620c0c9b495ba9 b=00d7ef95166bbb2df29157bf628d6fda136111c2f6c710ff166de601ee2b6ada -->

## Par 18
rótulo: ?
A: src/mcp/server.rs:2230 · git_branch · `fn git_branch(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " --abbrev-ref " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
B: src/mcp/server.rs:2245 · git_sujos · `fn git_sujos(root: &Root) -> usize`
```rust
{ runner :: run_tool ( " git " , & [ " status " , " --porcelain " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . lines ( ) . filter ( | l | ! l . trim ( ) . is_empty ( ) ) . count ( ) ) . unwrap_or ( 0 ) }
```
<!-- sim=0.8912 a=da28cce17ceae311a2e515b17776076cfc50a6cdded99437f639c3b93593d34a b=2034e536ff56a9c087d1c1efe98dd9b3ad0b2cdfd300b37d21e739f73cd4b693 -->

## Par 19
rótulo: ?
A: src/collectors/clippy.rs:400 · filtrar_excluidos · `pub fn filtrar_excluidos(mut hits: Vec<LintHit>, exclude: &[String]) -> Vec<LintHit>`
```rust
{ hits . retain ( | h | ! exclude :: excluido_por ( & h . path , exclude ) ) ; hits }
```
B: src/collectors/dart_analyze.rs:184 · filtrar_excluidos · `pub fn filtrar_excluidos(mut hits: Vec<LintHit>, exclude: &[String]) -> Vec<LintHit>`
```rust
{ hits . retain ( | h | ! exclude :: excluido_por ( & h . path , exclude ) ) ; hits }
```
<!-- sim=1.0000 a=1dfeb3fdfd06476775bdb6c15480db72935623829e3b72adf62eda4a5991762b b=1dfeb3fdfd06476775bdb6c15480db72935623829e3b72adf62eda4a5991762b -->

## Par 20
rótulo: ?
A: src/collectors/clippy.rs:112 · collect_with_bin · `pub fn collect_with_bin( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, ) -> Result<ClippyOutcome, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) && leitura . frescor . is_fresh ( ) { return Ok ( ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } ) ; } correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) }
```
B: src/collectors/clippy.rs:136 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ClippyOutcome>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " clippy " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.9440 a=de84d84e551c54886e5f39d6250736badf8a10abae854fb2d84ef1d10693c479 b=957615c5176925a90ac0c355063c440b755f31c51b9cf62f83b1580ed5680022 -->
