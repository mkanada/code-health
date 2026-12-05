# Calibração semântica

Modelo: `vuongnguyen2212/CodeRankEmbed`
Linguagem: `rust`
Semente: `20261205` (mesma semente, mesmo arquivo)
Gerado em: 2026-12-05T09:47:23+00:00 · origem: `/home/mauricio/IdeaProjects/code-health`
Candidatos ≥ 0,85 por faixa: 2 em [0,97; 1] · 1 em [0,94; 0,97) · 4 em [0,90; 0,94) · 10 em [0,85; 0,90)
Cotas: 5 · 5 · 5 · 5
Notas:
- faixa [0,97; 1]: 2 pares (cota 5; faltaram 3)
- faixa [0,94; 0,97): 1 pares (cota 5; faltaram 4)
- faixa [0,90; 0,94): 4 pares (cota 5; faltaram 1)
- faixa [0,97; 1] completada com par da faixa [0,85; 0,90)
- faixa [0,97; 1] completada com par da faixa [0,85; 0,90)
- faixa [0,97; 1] completada com par da faixa [0,85; 0,90)
- faixa [0,97; 1] completada com par da faixa [0,85; 0,90)
- faixa [0,97; 1] completada com par da faixa [0,85; 0,90)
- amostra com 17 pares (pedidos 20; só havia 17 ≥ 0,85)

Como rotular: troque `rótulo: ?` por `rótulo: dup` (duplicação de
verdade, vale refatorar), `rótulo: parecido` (semelhante, mas não vale
unificar) ou `rótulo: não`. `?` conta como sem resposta e sai do cálculo.
Não olhe a similaridade (ela está oculta nos comentários HTML no fim de
cada seção).

## Par 1
rótulo: ?
A: src/units/dart.rs:26 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_declaration " | " local_function_declaration " => Some ( UnitKind :: Function ) , " method_declaration " => Some ( UnitKind :: Method ) , " function_expression " => Some ( UnitKind :: Closure ) , " if_statement " | " switch_statement " | " switch_expression " | " for_statement " | " while_statement " | " do_statement " => Some ( UnitKind :: Block ) , _ => None , } }
```
B: src/units/rust.rs:16 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_item " => Some ( UnitKind :: Function ) , " closure_expression " => Some ( UnitKind :: Closure ) , " if_expression " | " match_expression " | " for_expression " | " while_expression " | " loop_expression " => Some ( UnitKind :: Block ) , _ => None , } }
```
<!-- sim=0.9201 a=ef176855a679d1237f5d5a2b7b6b2ab9834ac5bb2c406799a9620c0c9b495ba9 b=00d7ef95166bbb2df29157bf628d6fda136111c2f6c710ff166de601ee2b6ada -->

## Par 2
rótulo: ?
A: src/units/dart.rs:92 · nome_do_tipo · `fn nome_do_tipo(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
B: src/units/rust.rs:106 · nome_de · `fn nome_de(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; if nome . kind ( ) != " identifier " { return None ; } Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
<!-- sim=0.8900 a=3973928ec245a4b86bf5bd20bd3c9fb15f8ce9c473659af02e69d5d2394d48a4 b=9a29a5201f0ff5fadca92243584e2de91bde9878778b482e2f381f70df256088 -->

## Par 3
rótulo: ?
A: src/units/dart.rs:92 · nome_do_tipo · `fn nome_do_tipo(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
B: src/units/dart.rs:138 · nome_simples · `fn nome_simples(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ if let Some ( nome ) = sig . child_by_field_name ( " name " ) { return Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) ; } None }
```
<!-- sim=0.8686 a=3973928ec245a4b86bf5bd20bd3c9fb15f8ce9c473659af02e69d5d2394d48a4 b=1b01b39b28770cb1fc18d10835e81f02a6a0748d3bf4cffac1d659a88096cd92 -->

## Par 4
rótulo: ?
A: src/report/mod.rs:28 · ToolText.new · `pub fn new(cabecalho: impl Into<String>) -> Self`
```rust
{ Self { cabecalho : cabecalho . into ( ) , secoes : Vec :: new ( ) , avisos : Vec :: new ( ) , erro : false , } }
```
B: src/report/mod.rs:39 · ToolText.error · `pub fn error(mensagem: impl Into<String>) -> Self`
```rust
{ Self { cabecalho : mensagem . into ( ) , secoes : Vec :: new ( ) , avisos : Vec :: new ( ) , erro : true , } }
```
<!-- sim=0.9050 a=755a0df08ab67b74dfaa09720fcbaee877f3565a85f11070404b95d58737671c b=5010979138595e28a9ac3dcb38b31eb9bf3d82d6f0ca398b0e9634b5a1b07ecb -->

## Par 5
rótulo: ?
A: src/config.rs:203 · Config.load · `pub fn load(raiz: &Path) -> (Self, Vec<String>)`
```rust
{ let caminho = raiz . join ( " code-health.toml " ) ; let texto = match std :: fs :: read_to_string ( & caminho ) { Ok ( t ) => t , Err ( e ) if e . kind ( ) == std :: io :: ErrorKind :: NotFound => return ( Self :: default ( ) , vec ! [ ] ) , Err ( e ) => { let msg = format ! ( " {}: {e} " , caminho . display ( ) ) ; return ( Self :: default ( ) , vec ! [ format ! ( " não foi possível ler {msg} " ) ] ) ; } } ; match Self :: parse ( & texto , & caminho ) { Ok ( v ) => v , Err ( e ) => ( Self :: default ( ) , vec ! [ format ! ( " {e:#} " ) ] as Vec < String > ) , } }
```
B: src/config.rs:274 · Config.load_strict · `pub fn load_strict(raiz: &Path) -> Result<(Self, Vec<String>)>`
```rust
{ let caminho = raiz . join ( " code-health.toml " ) ; let texto = std :: fs :: read_to_string ( & caminho ) . with_context ( | | format ! ( " não foi possível ler {} " , caminho . display ( ) ) ) ? ; Self :: parse ( & texto , & caminho ) }
```
<!-- sim=0.8566 a=0a83d31c945251d8a43a7fea77c28db7e883651dd6b489cc8b726fa0fa81de44 b=5e4b0500b651a837a1dd5bb99baf5ad099c18a982ae9ef635a80eb52535d144a -->

## Par 6
rótulo: ?
A: src/mcp/server.rs:2215 · git_head · `fn git_head(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
B: src/mcp/server.rs:2230 · git_branch · `fn git_branch(root: &Root) -> Option<String>`
```rust
{ runner :: run_tool ( " git " , & [ " rev-parse " , " --abbrev-ref " , " HEAD " ] , root . path ( ) , Duration :: from_secs ( 10 ) , & [ ] , ) . ok ( ) . filter ( | o | o . status == Some ( 0 ) ) . map ( | o | o . stdout . trim ( ) . to_string ( ) ) . filter ( | s | ! s . is_empty ( ) ) }
```
<!-- sim=0.9803 a=c9bfffe2f4e9eba3005f49e73e61989c04eae74e9f5294d8a393a5ec790e1b58 b=da28cce17ceae311a2e515b17776076cfc50a6cdded99437f639c3b93593d34a -->

## Par 7
rótulo: ?
A: src/units/mod.rs:65 · UnitKind.as_str · `pub fn as_str(&self) -> &'static str`
```rust
{ match self { UnitKind :: Function => " function " , UnitKind :: Method => " method " , UnitKind :: Closure => " closure " , UnitKind :: Block => " block " , } }
```
B: src/units/mod.rs:76 · UnitKind.de_texto · `fn de_texto(s: &str) -> Option<UnitKind>`
```rust
{ match s { " function " => Some ( UnitKind :: Function ) , " method " => Some ( UnitKind :: Method ) , " closure " => Some ( UnitKind :: Closure ) , " block " => Some ( UnitKind :: Block ) , _ => None , } }
```
<!-- sim=0.8951 a=401ad2f9704d252d9a9146ff698f80691660af6c64300fc2caeb416444061931 b=cf086e557110a049bfe7f003eda0bb3d0f318b2ad75170a019a1ac9a8a2ffa78 -->

## Par 8
rótulo: ?
A: src/collectors/shear.rs:83 · collect_with_bin · `pub fn collect_with_bin( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, ) -> Result<ShearReport, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) && leitura . frescor . is_fresh ( ) { return Ok ( ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } ) ; } correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) }
```
B: src/collectors/shear.rs:104 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ShearReport>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " shear " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.9284 a=7b3c2edb66b7b609d75d6c455f2fa5b4099f5eecc90107f28604b5723dafc932 b=4d03ae26400dac855e1f8af757dba032219887b1e454b560845f3d5620f7218b -->

## Par 9
rótulo: ?
A: src/units/dart.rs:57 · brutas · `pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta>`
```rust
{ let mut saida = Vec :: new ( ) ; let mut pilha : Vec < ( tree_sitter :: Node < ' _ > , Option < String > ) > = vec ! [ ( * raiz , None ) ] ; while let Some ( ( no , tipo ) ) = pilha . pop ( ) { let tipo_filho = if eh_tipo ( no . kind ( ) ) { nome_do_tipo ( & no , texto ) . or ( tipo ) } else { tipo } ; if let Some ( kind ) = classifica ( no . kind ( ) ) && ! no . has_error ( ) { let nome = nome_de ( & no , texto , kind , tipo_filho . as_deref ( ) ) ; let corpo = if kind == UnitKind :: Block { Some ( no ) } else { corpo_de ( & no ) } ; if let Some ( corpo ) = corpo { let unidade = monta_bruta ( & no , texto , kind , nome , corpo ) ; saida . push ( unidade ) ; } } let mut cursor = no . walk ( ) ; for filho in no . children ( & mut cursor ) { pilha . push ( ( filho , tipo_filho . clone ( ) ) ) ; } } saida }
```
B: src/units/rust.rs:31 · brutas · `pub(crate) fn brutas(raiz: &tree_sitter::Node<'_>, texto: &str) -> Vec<Bruta>`
```rust
{ let mut saida = Vec :: new ( ) ; let mut pilha : Vec < ( tree_sitter :: Node < ' _ > , Option < String > , bool ) > = vec ! [ ( * raiz , None , false ) ] ; while let Some ( ( no , tipo_impl , em_teste ) ) = pilha . pop ( ) { let ( tipo_impl_filho , em_teste_filho ) = atualiza_contexto ( & no , texto , tipo_impl , em_teste ) ; if let Some ( mut tipo ) = classifica ( no . kind ( ) ) && ! no . has_error ( ) { let mut nome = nome_de ( & no , texto ) ; if tipo == UnitKind :: Function && tipo_impl_filho . is_some ( ) { tipo = UnitKind :: Method ; if let Some ( n ) = nome { nome = Some ( format ! ( " {}.{} " , tipo_impl_filho . clone ( ) . unwrap ( ) , n ) ) ; } } let corpo = if tipo == UnitKind :: Block { Some ( no ) } else { corpo_de ( & no ) } ; if let Some ( corpo ) = corpo { let unidade = monta_bruta ( & no , texto , tipo , nome , corpo , em_teste_filho ) ; saida . push ( unidade ) ; } } let mut cursor = no . walk ( ) ; for filho in no . children ( & mut cursor ) { pilha . push ( ( filho , tipo_impl_filho . clone ( ) , em_teste_filho ) ) ; } } saida }
```
<!-- sim=0.9257 a=b94a986f4815d5da99aaf33201368bda328d35bc169bc6373c5a3ebafbae81ea b=04188f4a5a2c7d3fcc3a88f4841bc2874ce1cd50a11c2d5057d7a3f31309c2ac -->

## Par 10
rótulo: ?
A: src/units/dart.rs:26 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_declaration " | " local_function_declaration " => Some ( UnitKind :: Function ) , " method_declaration " => Some ( UnitKind :: Method ) , " function_expression " => Some ( UnitKind :: Closure ) , " if_statement " | " switch_statement " | " switch_expression " | " for_statement " | " while_statement " | " do_statement " => Some ( UnitKind :: Block ) , _ => None , } }
```
B: src/units/mod.rs:65 · UnitKind.as_str · `pub fn as_str(&self) -> &'static str`
```rust
{ match self { UnitKind :: Function => " function " , UnitKind :: Method => " method " , UnitKind :: Closure => " closure " , UnitKind :: Block => " block " , } }
```
<!-- sim=0.8711 a=ef176855a679d1237f5d5a2b7b6b2ab9834ac5bb2c406799a9620c0c9b495ba9 b=401ad2f9704d252d9a9146ff698f80691660af6c64300fc2caeb416444061931 -->

## Par 11
rótulo: ?
A: src/units/dart.rs:26 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_declaration " | " local_function_declaration " => Some ( UnitKind :: Function ) , " method_declaration " => Some ( UnitKind :: Method ) , " function_expression " => Some ( UnitKind :: Closure ) , " if_statement " | " switch_statement " | " switch_expression " | " for_statement " | " while_statement " | " do_statement " => Some ( UnitKind :: Block ) , _ => None , } }
```
B: src/units/mod.rs:76 · UnitKind.de_texto · `fn de_texto(s: &str) -> Option<UnitKind>`
```rust
{ match s { " function " => Some ( UnitKind :: Function ) , " method " => Some ( UnitKind :: Method ) , " closure " => Some ( UnitKind :: Closure ) , " block " => Some ( UnitKind :: Block ) , _ => None , } }
```
<!-- sim=0.8710 a=ef176855a679d1237f5d5a2b7b6b2ab9834ac5bb2c406799a9620c0c9b495ba9 b=cf086e557110a049bfe7f003eda0bb3d0f318b2ad75170a019a1ac9a8a2ffa78 -->

## Par 12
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

## Par 13
rótulo: ?
A: src/collectors/clippy.rs:136 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ClippyOutcome>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " clippy " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
B: src/collectors/shear.rs:104 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, shear_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ShearReport>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ShearReport > ( root , " shear " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " shear " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ShearReport { items : filtrar_excluidos ( leitura . dados . items , & cfg . general . exclude ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , shear_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.8546 a=957615c5176925a90ac0c355063c440b755f31c51b9cf62f83b1580ed5680022 b=4d03ae26400dac855e1f8af757dba032219887b1e454b560845f3d5620f7218b -->

## Par 14
rótulo: ?
A: src/units/mod.rs:65 · UnitKind.as_str · `pub fn as_str(&self) -> &'static str`
```rust
{ match self { UnitKind :: Function => " function " , UnitKind :: Method => " method " , UnitKind :: Closure => " closure " , UnitKind :: Block => " block " , } }
```
B: src/units/rust.rs:16 · classifica · `fn classifica(kind: &str) -> Option<UnitKind>`
```rust
{ match kind { " function_item " => Some ( UnitKind :: Function ) , " closure_expression " => Some ( UnitKind :: Closure ) , " if_expression " | " match_expression " | " for_expression " | " while_expression " | " loop_expression " => Some ( UnitKind :: Block ) , _ => None , } }
```
<!-- sim=0.8509 a=401ad2f9704d252d9a9146ff698f80691660af6c64300fc2caeb416444061931 b=00d7ef95166bbb2df29157bf628d6fda136111c2f6c710ff166de601ee2b6ada -->

## Par 15
rótulo: ?
A: src/store/mod.rs:344 · Store.vetor · `pub fn vetor(&self, hash: &str, model: &str) -> anyhow::Result<Option<(i64, Vec<f32>)>>`
```rust
{ let linha : Option < ( i64 , Vec < u8 > ) > = self . conn . query_row ( " SELECT dim, vector FROM embeddings WHERE hash = ?1 AND model = ?2 " , rusqlite :: params ! [ hash , model ] , | l | Ok ( ( l . get ( 0 ) ? , l . get ( 1 ) ? ) ) , ) . optional ( ) ? ; Ok ( linha . map ( | ( dim , bytes ) | { let ( inteiros , resto ) = bytes . as_chunks :: < 4 > ( ) ; debug_assert ! ( resto . is_empty ( ) , " BLOB de vetor quebrado " ) ; let nums = inteiros . iter ( ) . map ( | c | f32 :: from_le_bytes ( * c ) ) . collect ( ) ; ( dim , nums ) } ) ) }
```
B: src/store/mod.rs:364 · Store.vetores_modelo · `pub fn vetores_modelo( &self, model: &str, ) -> anyhow::Result<std::collections::HashMap<String, Vec<f32>>>`
```rust
{ let mut stmt = self . conn . prepare ( " SELECT hash, vector FROM embeddings WHERE model = ?1 " ) ? ; let linhas = stmt . query_map ( rusqlite :: params ! [ model ] , | l | { let hash : String = l . get ( 0 ) ? ; let bytes : Vec < u8 > = l . get ( 1 ) ? ; Ok ( ( hash , bytes ) ) } ) ? ; let mut mapa = std :: collections :: HashMap :: new ( ) ; for linha in linhas { let ( hash , bytes ) = linha ? ; let ( inteiros , resto ) = bytes . as_chunks :: < 4 > ( ) ; debug_assert ! ( resto . is_empty ( ) , " BLOB de vetor quebrado " ) ; let nums = inteiros . iter ( ) . map ( | c | f32 :: from_le_bytes ( * c ) ) . collect ( ) ; mapa . insert ( hash , nums ) ; } Ok ( mapa ) }
```
<!-- sim=0.8621 a=039527b297bd24db25d71bf44bc3daa761be650ee0b8296ee2cf3147c10a6527 b=a3bc77fb574fb9ef552076ca4a14c98bd2e893da11610557c3bf1688f41705a1 -->

## Par 16
rótulo: ?
A: src/collectors/clippy.rs:112 · collect_with_bin · `pub fn collect_with_bin( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, ) -> Result<ClippyOutcome, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) && leitura . frescor . is_fresh ( ) { return Ok ( ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } ) ; } correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) }
```
B: src/collectors/clippy.rs:136 · collect_lento · `pub fn collect_lento( root: &Root, workspace: &Path, cfg: &Config, cargo_bin: &str, refresh: bool, ) -> Result<cache::DadoLento<ClippyOutcome>, CollectError>`
```rust
{ let rel = root . rel ( workspace ) ; let params = serde_json :: json ! ( { " exclude " : cfg . general . exclude , " scope " : rel } ) ; let chave = cache :: chave ( & rel , & params ) ; if ! refresh && let Some ( leitura ) = cache :: ler :: < ClippyReport > ( root , " clippy " , & chave ) { let aviso_stale = if leitura . frescor . is_fresh ( ) { None } else { Some ( cache :: aviso_stale ( " clippy " , leitura . idade ) ) } ; return Ok ( cache :: DadoLento { dados : ClippyOutcome { report : ClippyReport { hits : filtrar_excluidos ( leitura . dados . hits , & cfg . general . exclude ) , } , avisos : Vec :: new ( ) , } , aviso_stale , } ) ; } Ok ( cache :: DadoLento { dados : correr_e_gravar ( root , workspace , cfg , cargo_bin , & params , & chave ) ? , aviso_stale : None , } ) }
```
<!-- sim=0.9493 a=de84d84e551c54886e5f39d6250736badf8a10abae854fb2d84ef1d10693c479 b=957615c5176925a90ac0c355063c440b755f31c51b9cf62f83b1580ed5680022 -->

## Par 17
rótulo: ?
A: src/units/dart.rs:138 · nome_simples · `fn nome_simples(sig: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ if let Some ( nome ) = sig . child_by_field_name ( " name " ) { return Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) ; } None }
```
B: src/units/rust.rs:106 · nome_de · `fn nome_de(no: &tree_sitter::Node<'_>, texto: &str) -> Option<String>`
```rust
{ let nome = no . child_by_field_name ( " name " ) ? ; if nome . kind ( ) != " identifier " { return None ; } Some ( texto [ nome . start_byte ( ) .. nome . end_byte ( ) ] . to_string ( ) ) }
```
<!-- sim=0.8548 a=1b01b39b28770cb1fc18d10835e81f02a6a0748d3bf4cffac1d659a88096cd92 b=9a29a5201f0ff5fadca92243584e2de91bde9878778b482e2f381f70df256088 -->
