# Calibração semântica

Modelo: `unclemusclez/jina-embeddings-v2-base-code`
Linguagem: `dart`
Semente: `20261205` (mesma semente, mesmo arquivo)
Gerado em: 2026-12-05T09:35:10+00:00 · origem: `/home/mauricio/IdeaProjects/zywny-aprendizado`
Candidatos ≥ 0,85 por faixa: 151 em [0,97; 1] · 171 em [0,94; 0,97) · 409 em [0,90; 0,94) · 1246 em [0,85; 0,90)
Cotas: 10 · 10 · 10 · 10
Notas: nenhuma (todas as faixas tinham pares suficientes)

Como rotular: troque `rótulo: ?` por `rótulo: dup` (duplicação de
verdade, vale refatorar), `rótulo: parecido` (semelhante, mas não vale
unificar) ou `rótulo: não`. `?` conta como sem resposta e sai do cálculo.
Não olhe a similaridade (ela está oculta nos comentários HTML no fim de
cada seção).

## Par 1
rótulo: ?
A: lib/hanon/hanon_octaves.dart:326 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote half ( Pitch pitch , int staff , { bool chord = false , int ? finger } ) => PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , chord : chord , finger : finger , ) ; PatternNote rest ( int staff ) => PatternNote . rest ( ticks : kPatternDivisions , type : ' quarter ' , staff : staff ) ; return hanonByBeat ( [ half ( const Pitch ( ' E ' , - 1 , 4 ) , 1 ) , half ( const Pitch ( ' E ' , - 1 , 5 ) , 1 , chord : true , finger : 4 ) , rest ( 1 ) , ] , [ half ( hanonPitch ( - 7 ) , 2 ) , half ( hanonPitch ( 0 ) , 2 , chord : true ) , rest ( 2 ) ] , ) ; }
```
B: lib/hanon/hanon_quads.dart:151 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ; return hanonByBeat ( [ whole ( 0 , 1 , 2 ) ] , [ whole ( - 7 , 2 , null ) ] ) ; }
```
<!-- sim=0.9545 a=379d31a1f58c6bd3c2c340b5c1f8181b1dde7bce283efc5126f3c64568848ef2 b=ceb157aac3d6c2c7c37668cd1dd7c456512454826a5c842e5a5464f91ba1eb1a -->

## Par 2
rótulo: ?
A: lib/aluno/aluno_home_screen.dart:139 · AlunoHomeScreen._avisar · `void _avisar(BuildContext context, MensagemDeTela? mensagem)`
```dart
{ final texto = mensagem ?. texto ; if ( texto == null ) return ; ScaffoldMessenger . of ( context ) .. hideCurrentSnackBar ( ) .. showSnackBar ( SnackBar ( content : Text ( texto ) ) ) ; }
```
B: lib/professor/professor_home_screen.dart:167 · ProfessorHomeScreen._avisar · `static void _avisar(BuildContext context, MensagemDeTela? mensagem)`
```dart
{ final texto = mensagem ?. texto ; if ( texto == null ) return ; ScaffoldMessenger . of ( context ) .. hideCurrentSnackBar ( ) .. showSnackBar ( SnackBar ( content : Text ( texto ) ) ) ; }
```
<!-- sim=1.0000 a=c337eaee34e418c80b7083ecbe1873f964d26b9030249c339b1a1541d1a0e85f b=c337eaee34e418c80b7083ecbe1873f964d26b9030249c339b1a1541d1a0e85f -->

## Par 3
rótulo: ?
A: lib/hanon/hanon_double.dart:194 · _hand · `List<PatternNote> _hand( HanonInterval interval, _Plan plan, { required bool right, })`
```dart
{ final fingers = hanonDoubleFingers ( interval , right : right ) ; final home = right ? 1 : 2 ; final notes = < PatternNote > [ ] ; for ( var n = 0 ; n < hanonDoubleNotes ; n ++ ) { final low = plan . degrees [ n ] + interval . shift ; final staff = plan . staffOf ( n ) ; for ( final ( i , degree ) in [ low , low + interval . span ] . indexed ) { notes . add ( PatternNote ( pitch : hanonPitch ( degree ) , ticks : _sixteenth , type : ' 16th ' , staff : home , shownStaff : staff == home ? null : staff , chord : i > 0 , finger : plan . shown ( n ) ? ( i == 0 ? fingers . low : fingers . high ) : null , fingerBelow : ! right && staff == 1 , ) , ) ; } } return notes ; }
```
B: lib/hanon/hanon_triple.dart:155 · _right · `List<PatternNote> _right()`
```dart
{ final notes = < PatternNote > [ ] ; for ( var bar = 0 ; bar < hanonTripleBars ; bar ++ ) { final upper = hanonTripleUpper ( bar ) ; final shown = hanonTripleRightShown ( bar ) ; final shownStaff = hanonTripleRightStaff ( bar ) ; for ( var c = 0 ; c < hanonTripleColumns ; c ++ ) { final fingers = hanonTripleRightFingers ( bar , c ) ; for ( final ( i , degree ) in [ upper [ c ] - hanonTripleRightGap , upper [ c ] , ] . indexed ) { notes . add ( PatternNote ( pitch : hanonPitch ( degree ) , ticks : _sixteenth , type : ' 16th ' , staff : 1 , shownStaff : shownStaff == 1 ? null : shownStaff , chord : i > 0 , finger : shown . contains ( c ) ? ( i == 0 ? fingers . low : fingers . high ) : null , ) , ) ; } } } return notes ; }
```
<!-- sim=0.9319 a=0471b07cee0e000872904b3d558ffe0f450992a76e93c7e61fcc8f43bdfd95f0 b=f29862ba8c209ef86442f95e47e7ed9a728134316e93d2d964861cdc0c0904af -->

## Par 4
rótulo: ?
A: lib/aluno/fila_de_rodadas_prefs.dart:19 · FilaDeRodadasPrefs.carregar · `@override Future<FilaDeRodadas> carregar()`
```dart
async { final texto = await _prefs . getString ( chave ) ; if ( texto == null ) return const FilaDeRodadas ( ) ; final Object ? lido ; try { lido = jsonDecode ( texto ) ; } on FormatException { return const FilaDeRodadas ( ) ; } if ( lido is ! Map ) return const FilaDeRodadas ( ) ; return FilaDeRodadas . fromJson ( Map < String , Object ? > . from ( lido ) ) ; }
```
B: lib/aluno/rotina_envio_prefs.dart:20 · RotinaEnvioPrefs.carregar · `@override Future<PendenciasDoEnvio> carregar()`
```dart
async { final texto = await _prefs . getString ( chave ) ; if ( texto == null ) return const PendenciasDoEnvio ( ) ; final Object ? lido ; try { lido = jsonDecode ( texto ) ; } on FormatException { return const PendenciasDoEnvio ( ) ; } if ( lido is ! Map ) return const PendenciasDoEnvio ( ) ; return PendenciasDoEnvio . fromJson ( Map < String , Object ? > . from ( lido ) ) ; }
```
<!-- sim=0.9385 a=3c97cca58f250482d1c92df9c230a8f98d000763c986d257f45b59600a30219f b=51e4013d46b0ad0641028e31bdf0bf26fd48a907ef7ec31502c7ab8503c90af9 -->

## Par 5
rótulo: ?
A: lib/sight_reading/sight_generator.dart:193 · sightPhraseExercise · `SightExercise sightPhraseExercise( SightStep step, Random rng, { SightPlan? plan, })`
```dart
{ final recipe = step . recipe ! ; plan ??= sightPlan ( recipe , rng , minor : step . tonic . endsWith ( ' m ' ) ) ; assert ( plan . barTicks == step . ticksPerMeasure , ' o compasso do plano ' ) ; final harmony = sightProgression ( plan , recipe , rng ) ; final right = _planTune ( step , rng , ( plan : plan , harmony : harmony , range : recipe . rightRange , ) ) ; final left = _planBass ( step , plan , harmony ) ; final silent = [ for ( var m = 0 ; m < plan . bars ; m ++ ) [ _Fig ( step . unitsPerMeasure ) ] , ] ; final ( r , l ) = switch ( step . hands ) { SightHands . right => ( right , silent ) , SightHands . left => ( silent , right ) , SightHands . both => ( right , left ) , } ; return SightExercise ( step : step , right : [ _voice ( r ) ] , left : [ _voice ( l ) ] , texture : step . hands == SightHands . both ? SightTexture . acompanhamento : null , harmony : harmony , ) ; }
```
B: lib/sight_reading/sight_recipe_generator.dart:192 · _RecipeDraft._planAndHarmony · `void _planAndHarmony()`
```dart
{ drawn = sightPlan ( recipe , rng , minor : minor ) ; short = drawn . meter == ' 2/4 ' ; broad = drawn . meter == ' 12/8 ' ; plan = short || broad ? SightPlan ( form : drawn . form , phrases : drawn . phrases , home : drawn . home , meter : short ? ' 4/4 ' : ' 6/8 ' , ) : drawn ; work = _workStep ( ) ; harmony = sightProgression ( plan , recipe , rng , chordsPerBar : plan . beats == 3 ? 1 : null , ) ; }
```
<!-- sim=0.8644 a=cd41058431e906463f4c3a6dfed1cd6b1d6efc564ba70cd35cdfe732aa1faf65 b=34a7df2bb787b113cf0b020848d452746a97dd3c989c3edcd928612bc27b92e3 -->

## Par 6
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:307 · generateHanonArpeggio · `HanonPiece generateHanonArpeggio(HanonArpeggioExercise ex, int tone)`
```dart
{ final t = hanonArpeggioTones [ tone ] ; return HanonPiece ( sections : [ HanonSection ( hanonByBeat ( _hand ( t , right : true ) , _hand ( t , right : false ) ) , times : 2 , ) , HanonSection ( _closing ( t ) ) , ] , time : ex . time , key : t . key , octaveShifts : [ if ( t . octaveShift ) const PatternOctaveShift ( from : 0 , to : 1 , startAfter : _shiftFirst * _sixteenth , endAfter : ( _shiftLast - 11 ) * _sixteenth , ) , ] , ) ; }
```
B: lib/hanon/hanon_broken_octaves.dart:194 · generateHanonBrokenOctaves · `HanonPiece generateHanonBrokenOctaves(HanonBrokenExercise ex, int tone)`
```dart
{ final marks = hanonBrokenOctaveMarks [ tone ] ; return HanonPiece ( sections : [ HanonSection ( hanonByBeat ( _hand ( tone , right : true ) , _hand ( tone , right : false ) ) , ) , if ( tone == _emIndex ) HanonSection ( _closing ( ) ) , ] , time : ex . time , key : hanonOctaveScaleTones [ tone ] . key , beamUnits : 2 * kPatternDivisions , octaveShifts : [ if ( marks . rightShift != null ) hanonOctaveRunShift ( marks . rightShift ! , staff : 1 ) , ] , ) ; }
```
<!-- sim=0.9199 a=429ba094d172c06f2f967fc5df8ffdd5d9d8800b218603d2b1cf1e496071f02f b=5affb412291b8add2b77e46a3d2c9de6ee0beb7f59d4e35af3b8d1868278f851 -->

## Par 7
rótulo: ?
A: lib/aluno/main.dart:26 · main · `Future<void> main()`
```dart
async { WidgetsFlutterBinding . ensureInitialized ( ) ; final busy = AppBusy ( ) ; await DiagLog . init ( busy : busy ) ; DiagScreens . registerState ( ) ; final store = await createPlatformAuthStore ( antesDeApagar : ( uid ) => apagarDadosDaConta ( FirebaseFirestore . instance , uid ) , ) ; final clock = SystemClock ( ) ; final aparelho = AparelhoDoApp ( ) ; final rotinas = firestoreRotinaRemote ( clock : clock ) ; runApp ( AlunoApp ( store : store , clock : clock , remote : firestoreTurmaRemote ( clock : clock ) , settings : aparelho . settings , configuracoes : ConfiguracoesDoAluno ( aparelho : aparelho , clock : clock , vinculo : firestoreVinculoRemote ( clock : clock ) , ) , ferramentas : rotinas == null ? null : FerramentasDoAluno ( remote : rotinas , progressoStore : RotinaProgressoPrefs ( ) , envioStore : RotinaEnvioPrefs ( ) , filaStore : FilaDeRodadasPrefs ( ) , novoDeps : ( ) => DepsDeExercicio ( clock : clock , aparelho : aparelho , usoNoCurso : false , ) , clock : clock , abridor : AbridorDePartitura ( remote : rotinas ) , ) , ) , ) ; }
```
B: lib/responsaveis/main.dart:16 · main · `Future<void> main()`
```dart
async { WidgetsFlutterBinding . ensureInitialized ( ) ; final store = await createPlatformAuthStore ( antesDeApagar : ( uid ) => apagarDadosDaConta ( FirebaseFirestore . instance , uid ) , ) ; await iniciarAvisosDoAparelho ( ) ; final clock = SystemClock ( ) ; runApp ( ResponsaveisApp ( store : store , remote : firestoreResponsaveisRemote ( ) , clock : clock , turma : firestoreTurmaRemote ( clock : clock ) , ) , ) ; }
```
<!-- sim=0.9180 a=2467d338280d3b02eddb74be7b337e391fcc5c2db2ccb02c333723223587c6be b=c9e7c0a47bd0e3cf038a28440a54b464a732db20c6e58f56286d80327635f90b -->

## Par 8
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:287 · half · `PatternNote half(Pitch pitch, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ;
```
B: lib/hanon/hanon_sustained.dart:284 · whole · `PatternNote whole(int degree, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
<!-- sim=0.9656 a=e3f578e836d418b72e87c1238fd3813f03c5c1e3971743b375f7c67b515b3e23 b=ef9aba2e113dee1277edf69d7ebe7703c95bd48f281540350356a3453cd130ac -->

## Par 9
rótulo: ?
A: lib/professor/colar_bloco_cubit.dart:131 · ColarBlocoCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
B: lib/professor/subir_partitura_cubit.dart:188 · SubirPartituraCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
<!-- sim=1.0000 a=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d b=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d -->

## Par 10
rótulo: ?
A: lib/course/exercise/chart_session.dart:671 · _median · `double _median(List<num> values)`
```dart
{ final sorted = [ ... values ] .. sort ( ) ; final mid = sorted . length ~/ 2 ; return sorted . length . isOdd ? sorted [ mid ] . toDouble ( ) : ( sorted [ mid - 1 ] + sorted [ mid ] ) / 2 ; }
```
B: lib/music_reading/music_hand.dart:134 · _median · `double _median(List<int> sorted)`
```dart
{ final mid = sorted . length ~/ 2 ; if ( sorted . length . isOdd ) return sorted [ mid ] . toDouble ( ) ; return ( sorted [ mid - 1 ] + sorted [ mid ] ) / 2 ; }
```
<!-- sim=0.9518 a=ba009b77dd2ae1e822638b711f4ce2249b378f7c54b1bfdd335ff86d80448943 b=0d56743f9736212afa215ea60daa0a13eeddf2c2a975064d7faf707d2edda698 -->

## Par 11
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:286 · _closing · `List<PatternNote> _closing(HanonArpeggioTone tone)`
```dart
{ PatternNote half ( Pitch pitch , int staff , int ? shown , int finger ) => PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ; PatternNote rest ( int staff ) => PatternNote . rest ( ticks : kPatternDivisions , type : ' quarter ' , staff : staff ) ; final right = _note ( tone , 0 , right : true ) ; final left = _note ( tone , 0 , right : false ) ; return hanonByBeat ( [ half ( right , 1 , 2 , tone . right . first ) , rest ( 1 ) ] , [ half ( left , 2 , null , tone . left . first ) , rest ( 2 ) ] , ) ; }
```
B: lib/hanon/hanon_quads.dart:152 · whole · `PatternNote whole(int degree, int staff, int? shown)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.8821 a=86832b12f7f3e41c72409a97cefbb108071209703b53e9ed90250faaa912867b b=5e64109c02329a8b04b0c3180ff531cf298d1314925a9794e3b47a7d98362fea -->

## Par 12
rótulo: ?
A: lib/hanon/hanon_repeated.dart:200 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown , PatternMark mark ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , mark : mark , ) ; return hanonByBeat ( [ whole ( - 7 , 1 , 2 , PatternMark . fermata ) ] , [ whole ( - 14 , 2 , null , PatternMark . fermataBelow ) ] , ) ; }
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9040 a=64cfb26e48b61ecbf039778a6f3cbbab22504eb11fb0d3ac847499100feae290 b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 13
rótulo: ?
A: lib/sight_reading/sight_etudes_phase5b.dart:769 · shift · `SightNote shift(SightNote n)`
```dart
=> SightNote ( n . ticks , tones : [ for ( final t in n . tones ) SightTone ( t . degree + degrees , t . alter ) ] , tie : n . tie , tuplet : n . tuplet , grace : [ for ( final t in n . grace ) SightTone ( t . degree + degrees , t . alter ) ] , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , tremolo : n . tremolo , ) ;
```
B: lib/sight_reading/sight_textures_phase4.dart:1078 · _respellNote · `SightNote _respellNote(SightNote n, String from, String to, int staff)`
```dart
=> SightNote ( n . ticks , tones : [ for ( final t in n . tones ) _respellTone ( t , from , to , staff ) ] , tie : n . tie , tuplet : n . tuplet , grace : [ for ( final t in n . grace ) _respellTone ( t , from , to , staff ) ] , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , ) ;
```
<!-- sim=0.9534 a=f069a584a7f9ba77def14cb18541f970ac8ba72f3837efc3f673486add691132 b=5907763f4ac9f576011f7f99d349d2f62a6b7523c550510fdcc77158426391fc -->

## Par 14
rótulo: ?
A: lib/hanon/hanon_legato.dart:372 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote half ( Pitch pitch , int staff , { bool chord = false } ) => PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , ) ; PatternNote rest ( int staff ) => PatternNote . rest ( ticks : kPatternDivisions , type : ' quarter ' , staff : staff ) ; return hanonByBeat ( [ half ( hanonPitch ( 0 ) , 1 ) , half ( const Pitch ( ' E ' , - 1 , 3 ) , 1 , chord : true ) , rest ( 1 ) , ] , [ half ( hanonPitch ( - 7 ) , 2 ) , half ( const Pitch ( ' E ' , - 1 , 2 ) , 2 , chord : true ) , rest ( 2 ) , ] , ) ; }
```
B: lib/hanon/hanon_sustained.dart:283 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , { bool chord = false } ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ; return hanonByBeat ( [ whole ( 21 , 1 ) , whole ( 23 , 1 , chord : true ) , whole ( 25 , 1 , chord : true ) , whole ( 28 , 1 , chord : true ) , ] , [ whole ( - 14 , 2 ) , whole ( - 12 , 2 , chord : true ) , whole ( - 10 , 2 , chord : true ) , whole ( - 7 , 2 , chord : true ) , ] , ) ; }
```
<!-- sim=0.9638 a=b9e79b8a576df6b038d6c977db70522c44a6be5c5c1647cef924a83e2fab1c7f b=31e5546ef8f8a88bc5e7e444f5da21afa82051199151ba8f6f5d12f3cdcb63fd -->

## Par 15
rótulo: ?
A: lib/hanon/hanon_legato.dart:372 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote half ( Pitch pitch , int staff , { bool chord = false } ) => PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , ) ; PatternNote rest ( int staff ) => PatternNote . rest ( ticks : kPatternDivisions , type : ' quarter ' , staff : staff ) ; return hanonByBeat ( [ half ( hanonPitch ( 0 ) , 1 ) , half ( const Pitch ( ' E ' , - 1 , 3 ) , 1 , chord : true ) , rest ( 1 ) , ] , [ half ( hanonPitch ( - 7 ) , 2 ) , half ( const Pitch ( ' E ' , - 1 , 2 ) , 2 , chord : true ) , rest ( 2 ) , ] , ) ; }
```
B: lib/hanon/hanon_tetrads.dart:322 · _finalChord · `List<PatternNote> _finalChord()`
```dart
{ List < PatternNote > hand ( List < int > midis , List < int ? > fingers , int staff ) => [ for ( final ( i , m ) in midis . indexed ) PatternNote ( pitch : _cMajor ( m ) , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : i > 0 , finger : fingers [ i ] , ) , ] ; return hanonByBeat ( hand ( [ 52 , 55 , 60 ] , [ 1 , 2 , 5 ] , 1 ) , hand ( [ 36 , 40 , 43 , 48 ] , [ null , null , null , null ] , 2 ) , ) ; }
```
<!-- sim=0.8684 a=b9e79b8a576df6b038d6c977db70522c44a6be5c5c1647cef924a83e2fab1c7f b=f49f0a934864044558957f0796daa9b3b054e9ceabc9262acc5194e976073ea1 -->

## Par 16
rótulo: ?
A: lib/course/exercise/follow_form_judges.dart:72 · FormQuizJudge.answer · `@override void answer(int choice, double beat)`
```dart
{ if ( _finished ) return ; for ( var k = 0 ; k < questions . length ; k ++ ) { final question = questions [ k ] ; if ( beat < question . beat - _eps ) return ; if ( _closed [ k ] || beat > question . beat + window + _eps ) continue ; _close ( k , choice ) ; return ; } }
```
B: lib/course/exercise/follow_form_judges.dart:84 · FormQuizJudge.tick · `@override void tick(double beat)`
```dart
{ if ( _finished ) return ; for ( var k = 0 ; k < questions . length ; k ++ ) { if ( ! _closed [ k ] && beat > questions [ k ] . beat + window + _eps ) { _close ( k , null ) ; } } }
```
<!-- sim=0.9744 a=c1597becac074b4c40b3c20f2cc342beaf521aa60a1722488b1068c5de6cca3a b=df929cbfb09c17d432d4c8ed5553ad7f8eb627c30424ae6226d8296bd6ae7678 -->

## Par 17
rótulo: ?
A: lib/hanon/hanon_generator.dart:406 · _final · `List<PatternNote> _final( List<int> degrees, { required bool right, int? finger, })`
```dart
{ final pitches = [ for ( final g in degrees ) hanonPitch ( g ) ] ; final low = pitches . first . midi < hanonRightLowAverage ; return [ for ( final ( i , pitch ) in pitches . indexed ) PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : right ? 1 : 2 , chord : i > 0 , finger : i == 0 ? finger : null , shownStaff : right && low ? 2 : null , ) , ] ; }
```
B: lib/hanon/hanon_pivot.dart:220 · _hold · `List<PatternNote> _hold( List<int> degrees, _Length length, { required bool right, int? shownStaff, })`
```dart
=> [ for ( final ( i , degree ) in degrees . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : length . ticks , type : ' half ' , dots : length . dots , staff : right ? 1 : 2 , chord : i > 0 , shownStaff : shownStaff , ) , ] ;
```
<!-- sim=0.9010 a=37ef2dbab5b2667662f7b53ef269f8899c5afd77db1555a3e5d64102be7f3724 b=b2306ebff0a48dfa59b3aa70994fe2bec0cefb40fac14cacfcb3c39ed62f92c9 -->

## Par 18
rótulo: ?
A: lib/hanon/hanon_broken_arpeggios.dart:218 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( Pitch pitch , int staff , { bool chord = false } ) => PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ; return hanonByBeat ( [ whole ( const Pitch ( ' C ' , 0 , 4 ) , 1 ) , whole ( const Pitch ( ' C ' , 0 , 5 ) , 1 , chord : true ) , ] , [ whole ( const Pitch ( ' C ' , 0 , 2 ) , 2 ) , whole ( const Pitch ( ' C ' , 0 , 3 ) , 2 , chord : true ) , ] , ) ; }
```
B: lib/hanon/hanon_quads.dart:151 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ; return hanonByBeat ( [ whole ( 0 , 1 , 2 ) ] , [ whole ( - 7 , 2 , null ) ] ) ; }
```
<!-- sim=0.9505 a=19f2cf292327445c94aef4ea812441d397e4fe7c1a90b5a98abcead8685a30ac b=ceb157aac3d6c2c7c37668cd1dd7c456512454826a5c842e5a5464f91ba1eb1a -->

## Par 19
rótulo: ?
A: lib/hanon/hanon_double.dart:194 · _hand · `List<PatternNote> _hand( HanonInterval interval, _Plan plan, { required bool right, })`
```dart
{ final fingers = hanonDoubleFingers ( interval , right : right ) ; final home = right ? 1 : 2 ; final notes = < PatternNote > [ ] ; for ( var n = 0 ; n < hanonDoubleNotes ; n ++ ) { final low = plan . degrees [ n ] + interval . shift ; final staff = plan . staffOf ( n ) ; for ( final ( i , degree ) in [ low , low + interval . span ] . indexed ) { notes . add ( PatternNote ( pitch : hanonPitch ( degree ) , ticks : _sixteenth , type : ' 16th ' , staff : home , shownStaff : staff == home ? null : staff , chord : i > 0 , finger : plan . shown ( n ) ? ( i == 0 ? fingers . low : fingers . high ) : null , fingerBelow : ! right && staff == 1 , ) , ) ; } } return notes ; }
```
B: lib/hanon/hanon_octave_scales.dart:397 · _hand · `List<PatternNote> _hand(HanonOctaveScaleTone tone, {required bool right})`
```dart
{ final home = right ? 1 : 2 ; final treble = tone . leftTreble ; final notes = < PatternNote > [ ] ; for ( var k = 0 ; k < hanonOctaveScalesLength ; k ++ ) { final octave = hanonOctaveScaleNotes ( tone , k , right : right ) ; final f = hanonOctaveFingers ( octave . low , right : right ) ; final shown = hanonOctaveFingersShown ( tone , k ) ; Clef ? clef ; if ( ! right && treble != null ) { if ( k == treble . first ) clef = Clef . treble ; if ( k == treble . last + 1 ) clef = Clef . bass ; } for ( final ( i , pitch ) in [ octave . low , octave . high ] . indexed ) { notes . add ( PatternNote ( pitch : pitch , ticks : _sixteenth , type : ' 16th ' , staff : home , clefChange : i == 0 ? clef : null , chord : i > 0 , finger : shown && ( right ? i == 1 : i == 0 ) ? ( right ? f . high : f . low ) : null , fingerBelow : ! right , ) , ) ; } } return notes ; }
```
<!-- sim=0.8668 a=0471b07cee0e000872904b3d558ffe0f450992a76e93c7e61fcc8f43bdfd95f0 b=621ef1fb351722aa25d5c547a50d0fc562340f9d06aca5104550a6777d3d5bbf -->

## Par 20
rótulo: ?
A: lib/hanon/hanon_double.dart:263 · whole · `List<PatternNote> whole(int low, int staff)`
```dart
=> [ for ( final ( i , degree ) in [ low , low + 5 ] . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : i > 0 , ) , ] ;
```
B: lib/hanon/hanon_pivot.dart:220 · _hold · `List<PatternNote> _hold( List<int> degrees, _Length length, { required bool right, int? shownStaff, })`
```dart
=> [ for ( final ( i , degree ) in degrees . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : length . ticks , type : ' half ' , dots : length . dots , staff : right ? 1 : 2 , chord : i > 0 , shownStaff : shownStaff , ) , ] ;
```
<!-- sim=0.9476 a=f9cd25ce5f75e0698b5c2cc4b8f4ad66d068ef896c625fab42eb23eeba2d5a53 b=b2306ebff0a48dfa59b3aa70994fe2bec0cefb40fac14cacfcb3c39ed62f92c9 -->

## Par 21
rótulo: ?
A: lib/hanon/hanon_chromatic.dart:458 · generateHanonChromatic · `HanonPiece generateHanonChromatic(HanonChromaticExercise ex)`
```dart
{ final sections = < HanonSection > [ ] ; final shifts = < PatternOctaveShift > [ ] ; var measure = 0 ; for ( final v in _variants ) { sections .. add ( HanonSection ( hanonByBeat ( _hand ( v , right : true ) , _hand ( v , right : false ) ) , times : 2 , text : v . label , ) , ) .. add ( HanonSection ( hanonByBeat ( _closing ( v , right : true ) , _closing ( v , right : false ) ) , ) , ) ; if ( v . shifted ) { shifts . add ( PatternOctaveShift ( from : measure + 3 , to : measure + 4 ) ) ; } measure += v . bars + 1 ; } return HanonPiece ( sections : sections , time : ex . time , octaveShifts : shifts , beamUnits : 6 * _sixteenth , ) ; }
```
B: lib/hanon/hanon_sustained.dart:309 · generateHanonSustained · `HanonPiece generateHanonSustained(HanonSustainedExercise ex)`
```dart
{ final beats = hanonSustainedBeats ( ) ; final body = < PatternNote > [ ] ; var slot = 0 ; for ( final beat in beats ) { body . addAll ( hanonByBeat ( _notes ( beat , slot , right : true ) , _notes ( beat , slot , right : false ) , ) , ) ; slot += beat . half ? 2 : 1 ; } return HanonPiece ( sections : [ HanonSection ( body , times : 2 ) , HanonSection ( _closing ( ) ) ] , time : ex . time , octaveShifts : hanonSustainedShifts ( ) , ) ; }
```
<!-- sim=0.8523 a=50ec5fa97c23fae7052d496f08537ca65b929fbe2e7f7b6d68fd4ffc37a27269 b=5f7ab105c81fa3557d2bbc59028d554dc4368b8846c243b8aabb8bb4f2ffb299 -->

## Par 22
rótulo: ?
A: lib/hanon/hanon_pairs.dart:156 · whole · `PatternNote whole(int degree, int staff)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , finger : 3 , ) ;
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9867 a=d4f862a8890f71ffbb2552b73f11f0276b0ed5fabf3c64733b3669b4319de798 b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 23
rótulo: ?
A: lib/sight_reading/sight_echo.dart:333 · _remake · `SightNote _remake(SightNote n, {bool? tie, bool unslurred = false})`
```dart
=> SightNote ( n . ticks , tones : n . tones , tie : tie ?? n . tie , tuplet : n . tuplet , grace : n . grace , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : unslurred ? null : n . slur , cue : n . cue , tremolo : n . tremolo , hidden : n . hidden , ) ;
```
B: lib/sight_reading/sight_etudes_phase5b.dart:769 · shift · `SightNote shift(SightNote n)`
```dart
=> SightNote ( n . ticks , tones : [ for ( final t in n . tones ) SightTone ( t . degree + degrees , t . alter ) ] , tie : n . tie , tuplet : n . tuplet , grace : [ for ( final t in n . grace ) SightTone ( t . degree + degrees , t . alter ) ] , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , tremolo : n . tremolo , ) ;
```
<!-- sim=0.8627 a=0e6537f9b3c600b25423d5c31555d33624fbc0c23820857ebb0afc40f812e31a b=f069a584a7f9ba77def14cb18541f970ac8ba72f3837efc3f673486add691132 -->

## Par 24
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:286 · _closing · `List<PatternNote> _closing(HanonArpeggioTone tone)`
```dart
{ PatternNote half ( Pitch pitch , int staff , int ? shown , int finger ) => PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ; PatternNote rest ( int staff ) => PatternNote . rest ( ticks : kPatternDivisions , type : ' quarter ' , staff : staff ) ; final right = _note ( tone , 0 , right : true ) ; final left = _note ( tone , 0 , right : false ) ; return hanonByBeat ( [ half ( right , 1 , 2 , tone . right . first ) , rest ( 1 ) ] , [ half ( left , 2 , null , tone . left . first ) , rest ( 2 ) ] , ) ; }
```
B: lib/hanon/hanon_broken_arpeggios.dart:219 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
<!-- sim=0.8582 a=86832b12f7f3e41c72409a97cefbb108071209703b53e9ed90250faaa912867b b=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 -->

## Par 25
rótulo: ?
A: lib/hanon/hanon_broken_octaves.dart:171 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( Pitch pitch , int staff , { bool chord = false } ) => PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ; return hanonByBeat ( [ whole ( const Pitch ( ' C ' , 0 , 4 ) , 1 ) , whole ( const Pitch ( ' C ' , 0 , 5 ) , 1 , chord : true ) , ] , [ whole ( const Pitch ( ' C ' , 0 , 2 ) , 2 ) , whole ( const Pitch ( ' C ' , 0 , 3 ) , 2 , chord : true ) , ] , ) ; }
```
B: lib/hanon/hanon_tetrads.dart:280 · half · `PatternNote half(int midi, int staff, int? shown)`
```dart
=> PatternNote ( pitch : hanonSpell ( midi , ' C ' ) , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , ) ;
```
<!-- sim=0.8540 a=19f2cf292327445c94aef4ea812441d397e4fe7c1a90b5a98abcead8685a30ac b=ff1b94453e0ba4c5b0311c0e0a110bb4d6644ee827f84272d3dcdb6cf17b72e2 -->

## Par 26
rótulo: ?
A: lib/hanon/hanon_quads.dart:151 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ; return hanonByBeat ( [ whole ( 0 , 1 , 2 ) ] , [ whole ( - 7 , 2 , null ) ] ) ; }
```
B: lib/hanon/hanon_trill.dart:207 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown , int finger ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ; return hanonByBeat ( [ whole ( 0 , 1 , 2 , 2 ) ] , [ whole ( - 7 , 2 , null , 3 ) ] ) ; }
```
<!-- sim=0.9981 a=ceb157aac3d6c2c7c37668cd1dd7c456512454826a5c842e5a5464f91ba1eb1a b=ed3376fb04edf5fedf40f747c2f15fd7969d037390e6c414126746cffcbdc356 -->

## Par 27
rótulo: ?
A: lib/hanon/hanon_legato.dart:325 · _chromaticHand · `List<PatternNote> _chromaticHand({required bool right})`
```dart
{ final home = right ? 1 : 2 ; final notes = < PatternNote > [ ] ; const perBar = hanonLegatoChromaticNotes ; for ( var n = 0 ; n < hanonLegatoChromaticBars * perBar ; n ++ ) { final bar = n ~/ perBar , col = n % perBar ; final descending = hanonLegatoChromaticDescends ( n ) ; final ( low , high ) = hanonLegatoChromaticThird ( n , octaves : right ? 0 : - 1 ) ; final staff = right ? hanonLegatoChromaticRightStaff ( bar , col ) : hanonLegatoChromaticLeftStaff ( bar , col ) ; final fingers = hanonLegatoChromaticFingers ( col , right : right , descending : descending , ) ; final shown = ( right ? hanonLegatoChromaticShownRight : hanonLegatoChromaticShownLeft ) [ bar ] . contains ( col ) ; final hollow = hanonLegatoChromaticHollow ( col , descending : descending ) ; for ( final ( i , pitch ) in [ low , high ] . indexed ) { notes . add ( PatternNote ( pitch : pitch , ticks : _sixteenth , type : ' 16th ' , staff : home , shownStaff : staff == home ? null : staff , chord : i > 0 , finger : shown ? ( i == 0 ? fingers . low : fingers . high ) : null , fingerBelow : ! right , hollow : hollow == i , ) , ) ; } } return notes ; }
```
B: lib/hanon/hanon_quads.dart:120 · _hand · `List<PatternNote> _hand(int bar, {required bool right})`
```dart
{ final groups = right ? hanonQuadsRightGroups ( bar ) : hanonQuadsLeftGroups ( bar ) ; final home = right ? 1 : 2 ; return [ for ( var n = 0 ; n < hanonQuadsNotes ; n ++ ) ( ) { final shown = right ? hanonQuadsRightStaff ( bar , n ) : hanonQuadsLeftStaff ( bar ) ; return PatternNote ( pitch : hanonPitch ( groups [ n ~/ 4 ] ) , ticks : _sixteenth , type : ' 16th ' , staff : home , shownStaff : shown == home ? null : shown , finger : hanonQuadsFingerShown ( bar , n ) ? hanonQuadsFinger ( n ) : null , fingerBelow : right ? hanonQuadsRightFingerBelow ( bar ) : hanonQuadsLeftFingerBelow ( bar ) , ) ; } ( ) , ] ; }
```
<!-- sim=0.8870 a=95f1fc9c80ec0bd42b7164715768d8bf37fe6b55860258e5f31b495625331807 b=73bd384ba3d420efba66e7d67ebf05633af2a0f3deb2a9a6c23701a172504318 -->

## Par 28
rótulo: ?
A: lib/chords/chord_ear_source.dart:68 · ChordEarSource.nextRound · `@override Future<ExerciseRound> nextRound(Random rng, {int roundIndex = 0})`
```dart
async { final step = _step ; return QuestionRound ( [ for ( final target in generateChords ( step , rng ) ) Question ( chord : target ) ] , timeLimit : step . timeLimit , byEar : true , ) ; }
```
B: lib/chords/chord_source.dart:59 · ChordTrainingSource.nextRound · `@override Future<ExerciseRound> nextRound(Random rng, {int roundIndex = 0})`
```dart
async { final step = _step ; return QuestionRound ( [ for ( final target in generateChords ( step , rng ) ) Question ( chord : target ) , ] , timeLimit : step . timeLimit ) ; }
```
<!-- sim=0.9758 a=963c3944c24496c47e8a1dfaa1a3c2ba0b0a00e84e24bb535bf32c1ec03c4510 b=8cc876922111c8f5dc4ca49dbc10fe0d18edc7b8cd86e2d0a9bdc548932bc021 -->

## Par 29
rótulo: ?
A: lib/hanon/hanon_broken_arpeggios.dart:218 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( Pitch pitch , int staff , { bool chord = false } ) => PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ; return hanonByBeat ( [ whole ( const Pitch ( ' C ' , 0 , 4 ) , 1 ) , whole ( const Pitch ( ' C ' , 0 , 5 ) , 1 , chord : true ) , ] , [ whole ( const Pitch ( ' C ' , 0 , 2 ) , 2 ) , whole ( const Pitch ( ' C ' , 0 , 3 ) , 2 , chord : true ) , ] , ) ; }
```
B: lib/hanon/hanon_repeated.dart:200 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff , int ? shown , PatternMark mark ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , mark : mark , ) ; return hanonByBeat ( [ whole ( - 7 , 1 , 2 , PatternMark . fermata ) ] , [ whole ( - 14 , 2 , null , PatternMark . fermataBelow ) ] , ) ; }
```
<!-- sim=0.9368 a=19f2cf292327445c94aef4ea812441d397e4fe7c1a90b5a98abcead8685a30ac b=64cfb26e48b61ecbf039778a6f3cbbab22504eb11fb0d3ac847499100feae290 -->

## Par 30
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:307 · generateHanonArpeggio · `HanonPiece generateHanonArpeggio(HanonArpeggioExercise ex, int tone)`
```dart
{ final t = hanonArpeggioTones [ tone ] ; return HanonPiece ( sections : [ HanonSection ( hanonByBeat ( _hand ( t , right : true ) , _hand ( t , right : false ) ) , times : 2 , ) , HanonSection ( _closing ( t ) ) , ] , time : ex . time , key : t . key , octaveShifts : [ if ( t . octaveShift ) const PatternOctaveShift ( from : 0 , to : 1 , startAfter : _shiftFirst * _sixteenth , endAfter : ( _shiftLast - 11 ) * _sixteenth , ) , ] , ) ; }
```
B: lib/hanon/hanon_broken_arpeggios.dart:241 · generateHanonBrokenArpeggio · `HanonPiece generateHanonBrokenArpeggio( HanonBrokenArpeggioExercise ex, int tone, )`
```dart
{ final marks = hanonBrokenArpeggioMarks [ tone ] ; return HanonPiece ( sections : [ HanonSection ( hanonByBeat ( _hand ( tone , right : true ) , _hand ( tone , right : false ) ) , times : 2 , ) , if ( tone == _emIndex ) HanonSection ( _closing ( ) ) , ] , time : ex . time , key : hanonArpeggioTones [ tone ] . key , beamUnits : 2 * kPatternDivisions , octaveShifts : [ if ( marks . rightShift != null ) hanonOctaveRunShift ( marks . rightShift ! , staff : 1 ) , ] , ) ; }
```
<!-- sim=0.9248 a=429ba094d172c06f2f967fc5df8ffdd5d9d8800b218603d2b1cf1e496071f02f b=77950b695df2b16d30f1ed7f4a6e9b8910513359a6ce27a0fe0d265d9eb0c56a -->

## Par 31
rótulo: ?
A: lib/sight_reading/sight_score.dart:583 · _shiftStarts · `bool _shiftStarts(List<int> sizes, int m)`
```dart
=> sizes [ m ] != 0 && ( m == 0 || sizes [ m - 1 ] != sizes [ m ] ) ;
```
B: lib/sight_reading/sight_score.dart:587 · _shiftStops · `bool _shiftStops(List<int> sizes, int m)`
```dart
=> sizes [ m ] != 0 && ( m == sizes . length - 1 || sizes [ m + 1 ] != sizes [ m ] ) ;
```
<!-- sim=0.9794 a=0fd445407d2623850df8a3392cd9f427525353a98b2f74bf3b5d86d0f59c320d b=d980223f48f26472d096beda1050466e5490b6430bb07928a1174efc79a52c7c -->

## Par 32
rótulo: ?
A: lib/professor/convidar_aluno_screen.dart:93 · ConvidarAlunoScreen._codigo · `Widget _codigo(BuildContext context, ConvidarAlunoState state)`
```dart
{ final t = context . zt ; final convite = state . convite ; if ( convite == null ) { return Text ( state . gerando ? ' Gerando o código… ' : limiteDeAlunosAtingido ( state . ocupados ) ? textoDoLimiteDeAlunos : ' Nenhum código gerado. ' , style : t . text . caption , textAlign : TextAlign . center , ) ; } return Column ( children : [ Text ( convite . exibicao , textAlign : TextAlign . center , style : t . text . display . copyWith ( fontSize : kZTypeScale . last ) , ) , const ZGap ( ZSpace . xs ) , Text ( ' Vale até  $ { textoDaDataHora ( convite . validoAte ) } . ' , textAlign : TextAlign . center , style : t . text . caption , ) , ] , ) ; }
```
B: lib/vinculo/compartilhar_screen.dart:270 · CompartilharScreen._codigo · `Widget _codigo(BuildContext context, CompartilharState state)`
```dart
{ final t = context . zt ; final convite = state . convite ; if ( convite == null ) { return Text ( ' Nenhum código gerado ainda. ' , style : t . text . caption , textAlign : TextAlign . center , ) ; } return Column ( children : [ Text ( convite . exibicao , textAlign : TextAlign . center , style : serifDisplay ( fontSize : kZTypeScale . last ) , ) , const ZGap ( ZSpace . xs ) , Text ( ' Vale até  $ { _dataHora ( convite . validoAte ) } . ' , textAlign : TextAlign . center , style : t . text . caption , ) , ] , ) ; }
```
<!-- sim=0.9630 a=246e801df05570ea3283fdb2f6807390769bec58ddbb341023d348b7989302d4 b=6086e57c5536407a122c7743ee29fd67a46bfe6517793ed994e8b38cb5d55007 -->

## Par 33
rótulo: ?
A: lib/hanon/hanon_legato.dart:547 · generateHanonLegato · `HanonPiece generateHanonLegato(HanonLegatoExercise ex)`
```dart
=> HanonPiece ( sections : [ HanonSection ( _study ( ) , times : 2 ) , HanonSection ( _body ( ) , times : 2 ) , HanonSection ( _scales ( ) , times : 2 ) , HanonSection ( _chromatic ( ) , times : 2 , time : ' 3/4 ' ) , HanonSection ( _closing ( ) , time : ' 3/4 ' ) , ] , time : ex . time , octaveShifts : const [ PatternOctaveShift ( from : hanonLegatoStudyBars + hanonLegatoOctaveBar , to : hanonLegatoStudyBars + hanonLegatoOctaveBar , ) , ] , beamUnits : 2 * kPatternDivisions , beamUnitsByTime : const { ' 3/4 ' : kPatternDivisions } , ) ;
```
B: lib/hanon/hanon_octaves.dart:397 · generateHanonOctaves · `HanonPiece generateHanonOctaves(HanonOctavesExercise ex)`
```dart
=> HanonPiece ( sections : [ HanonSection ( _held ( ) , times : 2 ) , HanonSection ( _arcs ( ) , times : 2 ) , HanonSection ( _wave ( ) , times : 2 ) , HanonSection ( _chromatic ( hanonOctavesChromaticOctaves , firstFingers : true ) , times : 2 , time : ' 3/4 ' , ) , HanonSection ( _chromatic ( hanonOctavesChromaticMinor17th , firstFingers : false ) , times : 2 , time : ' 3/4 ' , ) , HanonSection ( _closing ( ) , time : ' 3/4 ' ) , ] , time : ex . time , octaveShifts : _shifts ( ) , beamUnits : 2 * kPatternDivisions , beamUnitsByTime : const { ' 3/4 ' : kPatternDivisions } , ) ;
```
<!-- sim=0.9647 a=d0081261a2a380f5a425bc8cd7e87444d8f582d2bc78e43fffccf948787cec53 b=f7516068ea7237fe4419689b1850c92fee1e2f8d08608c03dffe917292dddff2 -->

## Par 34
rótulo: ?
A: lib/hanon/hanon_sustained.dart:215 · _notes · `List<PatternNote> _notes( HanonSustainedBeat beat, int index, { required bool right, })`
```dart
{ final hand = right ? beat . right : beat . left ; final staff = right ? 1 : 2 ; Clef ? clef ; if ( ! right && index == 12 ) clef = Clef . treble ; if ( ! right && index == 24 ) clef = Clef . bass ; final ticks = beat . half ? 2 * kPatternDivisions : kPatternDivisions ; final type = beat . half ? ' half ' : ' quarter ' ; return [ PatternNote ( pitch : hanonPitch ( hand . octave ) , ticks : ticks , type : type , staff : staff , clefChange : clef , ) , PatternNote ( pitch : hanonPitch ( hand . octave + 7 ) , ticks : ticks , type : type , staff : staff , chord : true , ) , ... _inner ( hand , beat . repeats , staff : staff , below : ! right ) , ] ; }
```
B: lib/hanon/hanon_tetrads.dart:322 · _finalChord · `List<PatternNote> _finalChord()`
```dart
{ List < PatternNote > hand ( List < int > midis , List < int ? > fingers , int staff ) => [ for ( final ( i , m ) in midis . indexed ) PatternNote ( pitch : _cMajor ( m ) , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : i > 0 , finger : fingers [ i ] , ) , ] ; return hanonByBeat ( hand ( [ 52 , 55 , 60 ] , [ 1 , 2 , 5 ] , 1 ) , hand ( [ 36 , 40 , 43 , 48 ] , [ null , null , null , null ] , 2 ) , ) ; }
```
<!-- sim=0.8875 a=eaa0fa98e7b9027c37719329abec162f1f40f93bed6164e4e63d7d8e76328ed1 b=f49f0a934864044558957f0796daa9b3b054e9ceabc9262acc5194e976073ea1 -->

## Par 35
rótulo: ?
A: lib/hanon/hanon_quads.dart:152 · whole · `PatternNote whole(int degree, int staff, int? shown)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ;
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9995 a=5e64109c02329a8b04b0c3180ff531cf298d1314925a9794e3b47a7d98362fea b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 36
rótulo: ?
A: lib/hanon/hanon_sixths.dart:277 · _whole · `PatternNote _whole(int degree, int staff, {bool chord = false, int? finger})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , finger : finger , fingerBelow : staff == 2 , ) ;
```
B: lib/hanon/hanon_triple.dart:212 · whole · `PatternNote whole( int degree, int finger, { required int staff, bool chord = false, })`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , finger : finger , ) ;
```
<!-- sim=0.9877 a=0f11e3745a84ce47532a2d508d3c690ecc23c0b5ed4e62a3e0a4f42f0d98d12c b=3eaf285ab57f2464f48c114285a37c48d0eb32df0dfb43a0edc3ddc1a378da99 -->

## Par 37
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:287 · half · `PatternNote half(Pitch pitch, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ;
```
B: lib/hanon/hanon_broken_octaves.dart:172 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
<!-- sim=0.9789 a=e3f578e836d418b72e87c1238fd3813f03c5c1e3971743b375f7c67b515b3e23 b=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 -->

## Par 38
rótulo: ?
A: lib/course/exercise/theory_topics.dart:192 · _relativeMajor · `TheoryCard _relativeMajor(TheoryDraw draw)`
```dart
{ final tonic = draw . tonic ; final right = relativeOf ( tonic , minor : true ) ; final choice = choices ( textOption ( ' $ { pcOf ( right ) } M ' , tonicName ( right ) ) , [ for ( final semis in [ 9 , 0 , 10 , 8 ] ) modeAt ( tonic , semis , minor : false ) , ] , allTones ( tonic , minor : false ) , draw . rng , ) ; return TheoryCard ( prompt : ' Qual é a relativa maior de  $ { tonicName ( tonic , minor : true ) } ? ' , explanation : ' A relativa maior fica 3 semitons **acima** da menor:  ' ' $ { tonicName ( tonic , minor : true ) }  sobe até  $ { tonicName ( right ) } . ' , options : choice . options , correct : choice . correct , ) ; }
```
B: lib/course/exercise/theory_topics.dart:244 · _parallelCount · `TheoryCard _parallelCount(TheoryDraw draw)`
```dart
{ final name = tonicName ( draw . tonic ) ; final minorName = tonicName ( draw . tonic , minor : true ) ; final choice = choices ( textOption ( ' 3 ' , ' 3 ' ) , [ textOption ( ' 0 ' , ' 0 ' ) , textOption ( ' 6 ' , ' 6 ' ) ] , [ for ( final n in [ ' 1 ' , ' 2 ' , ' 4 ' , ' 5 ' ] ) textOption ( n , n ) , ] , draw . rng , ) ; return TheoryCard ( prompt : ' Quantos bemóis a mais (ou sustenidos a menos) tem a homônima menor  ' ' de  $ name ? ' , explanation : ' $ minorName  tem 3 bemóis a mais que  $ name , contando cada sustenido  ' ' como um bemol a menos: a armadura desce 3 quintas. ' , options : choice . options , correct : choice . correct , ) ; }
```
<!-- sim=0.9110 a=4795d3ae36c40eedae3f953b653ccc1ee03c1ca6dd40d7e87752059dbb417f51 b=85affec0ce42a27f89dc7d25a908bcad4b047dae7fdbd195319ad5c84234d0ac -->

## Par 39
rótulo: ?
A: lib/course/ui/question/question_prompts.dart:59 · groovePrompt · `Widget groovePrompt({required Widget again, required bool noSound})`
```dart
{ return Builder ( builder : ( context ) { final t = context . zt ; return Column ( children : [ const ZGap ( ZSpace . l ) , Icon ( Icons . hearing , size : 56 , color : t . colors . inkCaption ) , const ZGap ( ZSpace . s ) , Text ( ' Que groove é este? ' , textAlign : TextAlign . center , style : t . text . display , ) , const ZGap ( ZSpace . m ) , again , const ZGap ( ZSpace . s ) , Text ( ' Escolha o groove. ' , textAlign : TextAlign . center , style : t . text . caption , ) , if ( noSound ) noSoundNote ( ) , ] , ) ; } , ) ; }
```
B: lib/course/ui/question/question_prompts.dart:306 · dictationPromptOf · `Widget dictationPromptOf({ required Widget reference, required Widget again, required bool noSound, required Widget score, })`
```dart
{ return Builder ( builder : ( context ) { final t = context . zt ; return Column ( children : [ const ZGap ( ZSpace . s ) , Text ( ' Toque as notas que ouviu ' , textAlign : TextAlign . center , style : t . text . display , ) , const ZGap ( ZSpace . xs ) , reference , const ZGap ( ZSpace . xs ) , Text ( ' A primeira já está escrita. Vale qualquer oitava. ' , textAlign : TextAlign . center , style : t . text . caption , ) , const ZGap ( ZSpace . m ) , again , if ( noSound ) noSoundNote ( ) , const ZGap ( ZSpace . m ) , score , const ZGap ( ZSpace . s ) , Icon ( Icons . piano , size : 28 , color : t . colors . inkCaption ) , ] , ) ; } , ) ; }
```
<!-- sim=0.9146 a=52540b2bdd575f78387dd33030d5d1d58149518cab1f3a04a3b006ae8cf9029a b=cea99bec3d25db8929ba8b1f7288183e53ea06439b6eb2f91e65f5ab95bf84ef -->

## Par 40
rótulo: ?
A: lib/course/exercise/comping_attacks.dart:144 · _slotIndexAt · `int _slotIndexAt(List<ChartSlot> slots, double beat)`
```dart
{ var found = - 1 ; for ( var i = 0 ; i < slots . length ; i ++ ) { if ( slots [ i ] . startBeat <= beat + _eps ) { found = i ; } else { break ; } } return found ; }
```
B: lib/course/exercise/follow_form_judges.dart:274 · FollowJudge._slotAt · `int _slotAt(double beat)`
```dart
{ var found = 0 ; for ( var k = 0 ; k < slots . length ; k ++ ) { if ( slots [ k ] . startBeat > beat + 1e-9 ) break ; found = k ; } return found ; }
```
<!-- sim=0.9601 a=bee2bc144db65d946f9d53d3ac95af83310e0d3cacfde2d2d9b4633ee5f0c1f7 b=d51317263c5c74020baf49dc4fd1662db0a515fd6025d5fe470f95ef1783178e -->
