# Calibração semântica

Modelo: `vuongnguyen2212/CodeRankEmbed`
Linguagem: `dart`
Semente: `20261205` (mesma semente, mesmo arquivo)
Gerado em: 2026-12-05T09:41:16+00:00 · origem: `/home/mauricio/IdeaProjects/zywny-aprendizado`
Candidatos ≥ 0,85 por faixa: 94 em [0,97; 1] · 93 em [0,94; 0,97) · 181 em [0,90; 0,94) · 291 em [0,85; 0,90)
Cotas: 10 · 10 · 10 · 10
Notas: nenhuma (todas as faixas tinham pares suficientes)

Como rotular: troque `rótulo: ?` por `rótulo: dup` (duplicação de
verdade, vale refatorar), `rótulo: parecido` (semelhante, mas não vale
unificar) ou `rótulo: não`. `?` conta como sem resposta e sai do cálculo.
Não olhe a similaridade (ela está oculta nos comentários HTML no fim de
cada seção).

## Par 1
rótulo: ?
A: lib/professor/rotina_do_aluno_cubit.dart:229 · RotinaDoAlunoCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
B: lib/professor/subir_partitura_cubit.dart:188 · SubirPartituraCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
<!-- sim=1.0000 a=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d b=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d -->

## Par 2
rótulo: ?
A: lib/hanon/hanon_fourfold.dart:217 · _closing · `List<PatternNote> _closing()`
```dart
{ List < PatternNote > whole ( int low , int staff ) => [ for ( final ( i , degree ) in [ low , low + 2 ] . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : i > 0 , ) , ] ; return hanonByBeat ( whole ( 7 , 1 ) , whole ( 0 , 2 ) ) ; }
```
B: lib/hanon/hanon_pairs.dart:155 · _closing · `List<PatternNote> _closing()`
```dart
{ PatternNote whole ( int degree , int staff ) => PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , finger : 3 , ) ; return hanonByBeat ( [ whole ( 7 , 1 ) ] , [ whole ( 0 , 2 ) ] ) ; }
```
<!-- sim=0.9125 a=9a7f466f55f6f94223b648cdd018acf9e72f0d1cc7bd45787267ec0c4be1b3ef b=60e10a4bba746ff4eb0c6c26607e50a7a1f4735ea3a4da90a896023b2c3b60ae -->

## Par 3
rótulo: ?
A: lib/hanon/hanon_stretch.dart:223 · whole · `List<PatternNote> whole(List<(int degree, int finger)> chord, int staff)`
```dart
=> [ for ( final ( i , ( degree , finger ) ) in chord . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : i > 0 , finger : finger , ) , ] ;
```
B: lib/hanon/hanon_tetrads.dart:323 · hand · `List<PatternNote> hand(List<int> midis, List<int?> fingers, int staff)`
```dart
=> [ for ( final ( i , m ) in midis . indexed ) PatternNote ( pitch : _cMajor ( m ) , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : i > 0 , finger : fingers [ i ] , ) , ] ;
```
<!-- sim=0.8686 a=c53cc3f80167da0e2e03e5e555eea2858181d58a6be6e861e464bae35f52e146 b=0b4af6c21a41e65cd43d5b89d053339c8b9be258ad4db9cccf07cb230779d974 -->

## Par 4
rótulo: ?
A: lib/aluno/professor_do_aluno_cubit.dart:15 · ProfessorDoAlunoCubit · `ProfessorDoAlunoCubit({ required this.remote, required this.alunoUid, this.esperaMaxima = const Duration(seconds: 20), }) : super(const ProfessorDoAlunoState())`
```dart
{ _assinatura = remote . vinculosDoAluno ( alunoUid ) . listen ( _aoChegar , onError : _aoFalhar ) ; }
```
B: lib/responsaveis/pedidos_do_filho_cubit.dart:16 · PedidosDoFilhoCubit · `PedidosDoFilhoCubit({ required this.remote, required this.alunoUid, this.esperaMaxima = const Duration(seconds: 20), }) : super(const PedidosDoFilhoState())`
```dart
{ _assinatura = remote . vinculosDoAluno ( alunoUid ) . listen ( _aoChegar , onError : _aoFalhar ) ; }
```
<!-- sim=1.0000 a=b70dbb8e10542727e36daaacf3cfce965e9707e597d1999a88839e7c5865d749 b=b70dbb8e10542727e36daaacf3cfce965e9707e597d1999a88839e7c5865d749 -->

## Par 5
rótulo: ?
A: lib/hanon/hanon_sixths.dart:277 · _whole · `PatternNote _whole(int degree, int staff, {bool chord = false, int? finger})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , finger : finger , fingerBelow : staff == 2 , ) ;
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9819 a=0f11e3745a84ce47532a2d508d3c690ecc23c0b5ed4e62a3e0a4f42f0d98d12c b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 6
rótulo: ?
A: lib/hanon/hanon_octaves.dart:397 · generateHanonOctaves · `HanonPiece generateHanonOctaves(HanonOctavesExercise ex)`
```dart
=> HanonPiece ( sections : [ HanonSection ( _held ( ) , times : 2 ) , HanonSection ( _arcs ( ) , times : 2 ) , HanonSection ( _wave ( ) , times : 2 ) , HanonSection ( _chromatic ( hanonOctavesChromaticOctaves , firstFingers : true ) , times : 2 , time : ' 3/4 ' , ) , HanonSection ( _chromatic ( hanonOctavesChromaticMinor17th , firstFingers : false ) , times : 2 , time : ' 3/4 ' , ) , HanonSection ( _closing ( ) , time : ' 3/4 ' ) , ] , time : ex . time , octaveShifts : _shifts ( ) , beamUnits : 2 * kPatternDivisions , beamUnitsByTime : const { ' 3/4 ' : kPatternDivisions } , ) ;
```
B: lib/hanon/hanon_trill.dart:225 · generateHanonTrill · `HanonPiece generateHanonTrill(HanonTrillExercise ex)`
```dart
=> HanonPiece ( sections : [ HanonSection ( _bars ( 1 , 6 ) , times : 2 ) , HanonSection ( _bars ( 7 , 54 ) , times : 2 ) , HanonSection ( _bars ( 55 , 61 ) , times : 2 ) , HanonSection ( _closing ( ) ) , ] , time : ex . time , beamUnits : 2 * kPatternDivisions , octaveShifts : const [ PatternOctaveShift ( from : 29 , to : 32 ) ] , ) ;
```
<!-- sim=0.9503 a=f7516068ea7237fe4419689b1850c92fee1e2f8d08608c03dffe917292dddff2 b=0dfdf85e2ea577080ae78b1ab572b1b361498fbce71fda0a3cbfcb3c84a8c54b -->

## Par 7
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:287 · half · `PatternNote half(Pitch pitch, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ;
```
B: lib/hanon/hanon_sustained.dart:284 · whole · `PatternNote whole(int degree, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
<!-- sim=0.9030 a=e3f578e836d418b72e87c1238fd3813f03c5c1e3971743b375f7c67b515b3e23 b=ef9aba2e113dee1277edf69d7ebe7703c95bd48f281540350356a3453cd130ac -->

## Par 8
rótulo: ?
A: lib/hanon/hanon_legato.dart:373 · half · `PatternNote half(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , ) ;
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9256 a=7330bd511c2080f9dc5b52ebee8f570d84ee0edb1a6c62ead1042782305cedd5 b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 9
rótulo: ?
A: lib/sight_reading/sight_pieces_phase4.dart:376 · _composeConsolation · `SightExercise _composeConsolation(_Setting setting)`
```dart
{ final ( : step , : recipe , : rng , : tonic ) = setting ; final minor = tonic . endsWith ( ' m ' ) ; final plan = _pieceSketch ( recipe , rng , minor : minor ) ; final work = _pieceStep ( step , recipe , tonic , durations : const [ 2 , 4 , 8 , 12 , 16 ] , ) ; final harmony = sightProgression ( plan , recipe , rng , chordsPerBar : 2 ) ; var melody = _planTune ( work , rng , ( plan : plan , harmony : harmony , range : ( low : - 3 , high : 6 ) , ) ) ; if ( recipe . harmony . contains ( ' V7inv ' ) ) { melody = _resolveSevenths ( melody , harmony , plan ) ; } final thumbs = _consolationThumbs ( melody , plan . bars , rng ) ; final ctx = ( harmony : harmony , thumbs : thumbs , work : work , recipe : recipe , plan : plan , melody : melody , rng : rng , ) ; final accompaniment = _consolationAccompaniment ( ctx ) ; final bass = _consolationBass ( ctx ) ; return SightExercise ( step : step , tonic : tonic , right : [ accompaniment , _voice ( thumbs . right ) ] , left : [ _voice ( thumbs . left ) , _voice ( bass ) ] , directions : _pieceDirections ( ( recipe : recipe , rng : rng , right : accompaniment , plan : plan , harmony : harmony , barTicks : work . ticksPerMeasure , ) ) , texture : SightTexture . acompanhamento , harmony : harmony , meter : ' 4/4 ' , form : plan . form , systemBreaks : _breaksOf ( plan ) , fitStaves : recipe . unlocked . contains ( SightFeature . clefChange ) , ) ; }
```
B: lib/sight_reading/sight_pieces_phase4.dart:885 · _composeFugue · `SightExercise _composeFugue(_Setting setting)`
```dart
{ final ( : step , : recipe , : rng , : tonic ) = setting ; final home = SightLocalKey . home ( minor : tonic . endsWith ( ' m ' ) ) ; final bars = rng . nextDouble ( ) < 0.6 ? 12 : 16 ; final plan = _fuguePlan ( home , bars ) ; final work = _pieceStep ( step , recipe , tonic , durations : const [ 1 , 2 , 4 , 8 , 16 ] , ) ; final harmony = sightProgression ( plan , recipe , rng , chordsPerBar : 1 ) ; final ctx = _fugueStart ( _fugueSubject ( rng ) , harmony , rng ) ; _fugueExposition ( ctx ) ; _fugueCounter ( ctx ) ; _fugueMiddle ( ctx ) ; _fugueEpisode ( ctx , bars ) ; _fugueCadence ( ctx , home ) ; final hands = _fugueHands ( ctx ) ; return SightExercise ( step : step , tonic : tonic , right : hands . right , left : hands . left , directions : _pieceDirections ( ( recipe : recipe , rng : rng , right : hands . right . first , plan : plan , harmony : harmony , barTicks : work . ticksPerMeasure , ) ) , harmony : harmony , meter : ' 4/4 ' , counterpoint : true , form : plan . form , systemBreaks : _breaksOf ( plan ) , fitStaves : recipe . unlocked . contains ( SightFeature . clefChange ) , ) ; }
```
<!-- sim=0.9119 a=c23f44acf8957d7efc7716a2741710b385c113469223ffea55e4059f04fd9e9b b=fd6765f753b1758641c2b0051e77b5741006d170e1a86e4ecfecc42b664eb96b -->

## Par 10
rótulo: ?
A: lib/sight_reading/sight_textures.dart:645 · _leftBars · `List<List<_Fig>> _leftBars(_Tex t, String id)`
```dart
{ final barTicks = t . step . ticksPerMeasure ; return [ for ( var m = 0 ; m < t . plan . bars ; m ++ ) [ for ( final span in _spansOf ( t . harmony , m , barTicks ) ) ... _leftSpan ( t , id , span ) , ] , ] ; }
```
B: lib/sight_reading/sight_tune.dart:983 · _planBass · `List<List<_Fig>> _planBass( SightStep step, SightPlan plan, List<SightHarmonySpan> harmony, )`
```dart
=> [ for ( var m = 0 ; m < plan . bars ; m ++ ) [ for ( final span in _spansOf ( harmony , m , step . ticksPerMeasure ) ) ... _bassOf ( span ) , ] , ] ;
```
<!-- sim=0.8640 a=2e9d45796ecdc7e3bf770e10adeb4ccbdf90ec15aeb413e431492b4e22983400 b=a09542dac592d8271aecd570c34f1e6af047cd347f8ef12f6105b651c98a1be8 -->

## Par 11
rótulo: ?
A: lib/hanon/hanon_repeated.dart:201 · whole · `PatternNote whole(int degree, int staff, int? shown, PatternMark mark)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , mark : mark , ) ;
```
B: lib/hanon/hanon_sixths.dart:277 · _whole · `PatternNote _whole(int degree, int staff, {bool chord = false, int? finger})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.9714 a=a0e51ef6d199f03be81eb23548a589c529e743947d830d82ca34ad40231e45b5 b=0f11e3745a84ce47532a2d508d3c690ecc23c0b5ed4e62a3e0a4f42f0d98d12c -->

## Par 12
rótulo: ?
A: lib/sight_reading/sight_textures_phase4.dart:81 · _leftWaltzLeap · `List<_Fig>? _leftWaltzLeap(_Tex t, SightHarmonySpan span, int ceiling)`
```dart
{ final units = span . ticks ~/ sightTicksPerUnit ; if ( t . step . compound || units % 4 != 0 || units < 8 ) return null ; final chord = span . chord ; final starts = [ 7 , 8 ] .. shuffle ( t . rng ) ; final maxBasses = [ t . lowBass ? - 3 : - 1 , - 2 , - 3 , - 4 , - 5 , - 6 ] ; for ( final count in [ 3 , 2 ] ) { for ( final maxBass in maxBasses ) { final bass = _bassUnder ( chord , maxBass ) ; for ( final gap in starts ) { final tones = _chordFrom ( span , bass . degree + gap , count ) ; if ( tones . length < count ) continue ; if ( count == 3 && t . rng . nextBool ( ) && tones . first . degree + 7 <= ceiling ) { tones . add ( SightTone ( tones . first . degree + 7 , tones . first . alter ) ) ; tones . sort ( ( a , b ) => a . degree . compareTo ( b . degree ) ) ; } if ( tones . first . degree - bass . degree > 9 ) continue ; final semis = sightMidi ( t . step . tonic , tones . first , staff : 2 ) - sightMidi ( t . step . tonic , bass , staff : 2 ) ; if ( semis < 12 || tones . last . degree > ceiling ) continue ; return [ _figOf ( 4 , [ bass ] ) , for ( var u = 4 ; u < units ; u += 4 ) _figOf ( 4 , tones ) , ] ; } } } return null ; }
```
B: lib/sight_reading/sight_textures_phase4.dart:168 · _leftMazurka · `List<_Fig>? _leftMazurka(_Tex t, SightHarmonySpan span, int ceiling)`
```dart
{ final units = span . ticks ~/ sightTicksPerUnit ; if ( t . step . compound || units != 12 ) return null ; final chord = span . chord ; final bass = _bassUnder ( chord , t . lowBass ? - 3 : - 1 ) ; final up = _leftTones ( chord , ceiling : ceiling ) ; if ( t . rng . nextDouble ( ) < 0.3 ) { final open = _chordFrom ( span , bass . degree , 3 ) ; if ( open . length == 3 ) { return [ _figOf ( 12 , [ open . first , open . last ] ) , ] ; } } return t . rng . nextBool ( ) ? [ _figOf ( 4 , [ bass ] ) , _figOf ( 4 , up ) , _figOf ( 4 , up ) , ] : [ _figOf ( 4 , [ bass ] ) , _figOf ( 8 , up ) , ] ; }
```
<!-- sim=0.8697 a=eb39012f1ab90fb2d408df39e3cdfb493663c733bb6b3a25fbcebb812bd6ee3b b=6ea5044c00f39a99bbc29a38a75d78d62d37f5b8c0e185ef44ac0e32db271010 -->

## Par 13
rótulo: ?
A: lib/course/score/round_score.dart:174 · rootsScore · `String rootsScore(List<Pitch> roots, {String time = '4/4'})`
```dart
{ final length = measureEighths ( time ) ; return _score ( [ for ( var i = 0 ; i < roots . length ; i ++ ) [ _Event ( duration : length , type : ' whole ' , pitch : roots [ i ] , noteIndex : i ) ] , ] , _plainHeading ( Clef . bass , null , time ) ) ; }
```
B: lib/course/score/round_score.dart:185 · chordScore · `String chordScore(List<Pitch> notes, {String? key, String time = '4/4'})`
```dart
{ final length = measureEighths ( time ) ; return _score ( [ [ for ( var i = 0 ; i < notes . length ; i ++ ) _Event ( duration : length , type : ' whole ' , pitch : notes [ i ] , noteIndex : i , chord : i > 0 , ) , ] , ] , _plainHeading ( Clef . treble , key , time ) ) ; }
```
<!-- sim=0.8673 a=85f07caa4503f1bd9b1e97deeb8ed29c2fd6ce35dbcd412a381b896c2ab21e88 b=88a6d4f8fd8c7240a580cc6d515f0cda354cb43fac08c3ce340a8589eb7e1d2d -->

## Par 14
rótulo: ?
A: lib/sight_reading/sight_integrated_source.dart:352 · SightIntegratedPreviewSource.nextRound · `@override Future<ExerciseRound> nextRound(Random rng, {int roundIndex = 0})`
```dart
async { _seed = rng . nextInt ( 1 << 31 ) ; return repeatRound ( ) ; }
```
B: lib/sight_reading/sight_reading_source.dart:470 · SightReviewSource.nextRound · `@override Future<ExerciseRound> nextRound(Random rng, {int roundIndex = 0})`
```dart
async { _lastSeed = rng . nextInt ( 1 << 31 ) ; return repeatRound ( ) ; }
```
<!-- sim=0.9193 a=12a0dc72d5e10c9ac45d2dfe5046c4d82119ced40f4e74b44c57924e13113f6d b=a10095d87e5614c5c03ad77ceb5dbb4e0ca33d9f970fc37cf535e59d7a5be01c -->

## Par 15
rótulo: ?
A: lib/hanon/hanon_quads.dart:152 · whole · `PatternNote whole(int degree, int staff, int? shown)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : 2 , fingerBelow : staff == 2 , ) ;
```
B: lib/hanon/hanon_triple.dart:212 · whole · `PatternNote whole( int degree, int finger, { required int staff, bool chord = false, })`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , finger : finger , ) ;
```
<!-- sim=0.9797 a=5e64109c02329a8b04b0c3180ff531cf298d1314925a9794e3b47a7d98362fea b=3eaf285ab57f2464f48c114285a37c48d0eb32df0dfb43a0edc3ddc1a378da99 -->

## Par 16
rótulo: ?
A: lib/chord_play/chord_play_source.dart:684 · openChordPlayCollectionFlow · `Future<void> openChordPlayCollectionFlow( BuildContext context, ChordPlayDeps args, )`
```dart
=> Navigator . of ( context ) . push < void > ( MaterialPageRoute < void > ( builder : ( _ ) => MusicCollectionScreen ( catalog : args . catalog , track : chordPlayListTrack ( ) , onSong : ( ctx , summary ) => openChordSongScreen ( ctx , args , summary ) , onListen : ( ctx , source ) => openMusicListen ( ctx , args . deps , source ) , ) , ) , ) ;
```
B: lib/music_track/music_collection_flow.dart:25 · openMusicCollectionFlow · `Future<void> openMusicCollectionFlow( BuildContext context, MusicCollectionDeps args, )`
```dart
=> Navigator . of ( context ) . push < void > ( MaterialPageRoute < void > ( builder : ( _ ) => MusicCollectionScreen ( catalog : args . catalog , onSong : ( ctx , summary ) => openMusicSongScreen ( ctx , args , summary ) , onListen : ( ctx , source ) => openMusicListen ( ctx , args . deps , source ) , ) , ) , ) ;
```
<!-- sim=0.9461 a=9ad6be10eb5bce840d2cfab27272db4795ea956e4818b3b092d98dff2fbacda1 b=4aadf7259877eb6a44c2c7f49818befc3b2a42a7ba363aa2c4da6d3da08f28b1 -->

## Par 17
rótulo: ?
A: lib/hanon/hanon_broken_octaves.dart:172 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
B: lib/hanon/hanon_tetrads.dart:280 · half · `PatternNote half(int midi, int staff, int? shown)`
```dart
=> PatternNote ( pitch : hanonSpell ( midi , ' C ' ) , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , ) ;
```
<!-- sim=0.8873 a=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 b=ff1b94453e0ba4c5b0311c0e0a110bb4d6644ee827f84272d3dcdb6cf17b72e2 -->

## Par 18
rótulo: ?
A: lib/sight_reading/sight_etudes_phase5.dart:84 · _etudeFor · `_Etude _etudeFor(String id, _Setting setting, SightForm? form)`
```dart
{ final ( : step , : recipe , : rng , : tonic ) = setting ; final compound = id == ' bellLeaps ' ; final drawn = sightPlan ( recipe , rng , minor : tonic . endsWith ( ' m ' ) , form : form ) ; final plan = SightPlan ( form : drawn . form , phrases : drawn . phrases , home : drawn . home , meter : compound ? ' 6/8 ' : ' 4/4 ' , ) ; final work = SightStep ( level : step . level , sub : step . sub , hands : step . hands , durations : _etudeDurations [ id ] ?? const [ 4 , 8 ] , patterns : const [ [ 1 , 2 , 3 ] , ] , bpm : step . bpm , label : step . label , high : recipe . rightRange . high , restChance : 0 , tonic : tonic , recipe : recipe , meter : plan . meter , ) ; final harmony = sightProgression ( plan , recipe , rng , chordsPerBar : _etudeChordsPerBar [ id ] ?? 1 , ) ; return _Etude ( step : step , recipe : recipe , rng : rng , tonic : tonic , plan : plan , harmony : harmony , work : work , ) ; }
```
B: lib/sight_reading/sight_etudes_phase5b.dart:392 · _cadenzaEtude · `_Etude _cadenzaEtude(_Setting s, int lines)`
```dart
{ final home = SightLocalKey . home ( minor : s . tonic . endsWith ( ' m ' ) ) ; final bars = lines + 4 ; final plan = SightPlan ( form : SightForm . phrase , home : home , meter : ' 4/4 ' , phrases : [ SightPhrasePlan ( kind : SightPhraseKind . phrase , bars : bars , startKey : home , key : home , cadence : SightCadence . perfect , ) , ] , ) ; final work = SightStep ( level : s . step . level , sub : s . step . sub , hands : s . step . hands , durations : const [ 4 , 8 ] , patterns : const [ [ 1 , 2 , 3 ] , ] , bpm : s . step . bpm , label : s . step . label , high : s . recipe . rightRange . high , restChance : 0 , tonic : s . tonic , recipe : s . recipe , meter : ' 4/4 ' , ) ; return _Etude ( step : s . step , recipe : s . recipe , rng : s . rng , tonic : s . tonic , plan : plan , harmony : _cadenzaHarmony ( home , s . rng , lines ) , work : work , ) ; }
```
<!-- sim=0.8574 a=8495c219f4a848582106d047da8a94277fe71d657ed2c9790f20c5ef22474f5e b=95b3f8a63e65ce2b260c11dac8f67bc8810cca52feedbcdb551cf96e1b85a6f1 -->

## Par 19
rótulo: ?
A: lib/hanon/hanon_arpeggios.dart:287 · half · `PatternNote half(Pitch pitch, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , shownStaff : shown , finger : finger , ) ;
```
B: lib/hanon/hanon_broken_octaves.dart:172 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
<!-- sim=0.9282 a=e3f578e836d418b72e87c1238fd3813f03c5c1e3971743b375f7c67b515b3e23 b=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 -->

## Par 20
rótulo: ?
A: lib/professor/convidar_aluno_cubit.dart:66 · ConvidarAlunoCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
B: lib/responsaveis/pedidos_do_filho_cubit.dart:80 · PedidosDoFilhoCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( busy : false , mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
<!-- sim=0.9641 a=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d b=360e4b4805802c0d84190dbd0d78e602860ca283e5c010b11b9a77e42883b5b1 -->

## Par 21
rótulo: ?
A: lib/sight_reading/sight_progress.dart:257 · SightProgress.startOf · `factory SightProgress.startOf( TrainingStep step, { SightTrack track = SightTrack.reading, int lapBest = 0, Map<int, List<ToneRecord>> tones = const {}, int nee`
```dart
=> SightProgress ( level : step . level , sub : step . sub , lapBest : lapBest , need : need , track : track , tone : step is HanonStep ? step . tone : 0 , tones : tones , ) ;
```
B: lib/sight_reading/sight_progress.dart:328 · SightProgress._copy · `SightProgress _copy({int? sub, int? clean, int? earHits, int? earTotal})`
```dart
=> SightProgress ( level : level , sub : sub ?? this . sub , clean : clean ?? this . clean , need : need , earHits : earHits ?? this . earHits , earTotal : earTotal ?? this . earTotal , lap : lap , lapBest : lapBest , track : track , tone : tone , tones : tones , ) ;
```
<!-- sim=0.8618 a=3eac489380e19d5b0dff9dbc38809fb6825e9f05c28d211e1c08bf5f26e2c616 b=812ffc0f11fa50b2ac286b25433cd680d1e137da951be321347dd42d0f852164 -->

## Par 22
rótulo: ?
A: lib/hanon/hanon_sustained.dart:257 · note · `PatternNote note(int degree, int i, {required bool upper})`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : _sixteenth , type : ' 16th ' , staff : staff , inner : true , chord : upper , finger : i == 0 ? finger ( upper ? 0 : 1 ) : null , fingerBelow : below , ) ;
```
B: lib/hanon/hanon_trill.dart:208 · whole · `PatternNote whole(int degree, int staff, int? shown, int finger)`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : shown , finger : finger , fingerBelow : staff == 2 , ) ;
```
<!-- sim=0.8640 a=cd3b25f6d0026bb5f5508fc08269e039fb11afe8f7e93994052f35a1bf1118b8 b=179cb314bb791ee6ae4e216dad024aa367ff1fda19645720be9c48bbaa579860 -->

## Par 23
rótulo: ?
A: lib/course/ui/curtain_cubit.dart:48 · CurtainCubit.start · `void start()`
```dart
{ _timer ??= clock . periodic ( const Duration ( milliseconds : 50 ) , ( _ ) => tick ( player . position . inMicroseconds / 1000 ) , ) ; }
```
B: lib/course/ui/echo_panel_cubit.dart:71 · EchoPanelCubit.start · `void start()`
```dart
{ _timer ??= clock . periodic ( const Duration ( milliseconds : 50 ) , ( _ ) => tick ( player . position . inMicroseconds / 1000 , playing : player . isPlaying , ) , ) ; }
```
<!-- sim=0.9525 a=cfddeb84b0aa1865dfc6d3e6bbd4b9ce1a2fb17cb60e701551ec22bacc02d121 b=625d2c7d044a1de10715ddf5f31fb2290375220bc17dc5dabb511ebcd17da67a -->

## Par 24
rótulo: ?
A: lib/sight_reading/sight_pieces.dart:115 · _composeChorale · `SightExercise _composeChorale(_Setting setting, {bool romantic = false})`
```dart
{ final ( : step , : recipe , : rng , : tonic ) = setting ; final minor = tonic . endsWith ( ' m ' ) ; final plan = _pieceSketch ( recipe , rng , minor : minor ) ; final work = _pieceStep ( step , recipe , tonic , durations : romantic ? const [ 2 , 4 , 4 , 8 ] : const [ 4 , 8 ] , ) ; final harmony = sightProgression ( plan , recipe , rng , chordsPerBar : 2 ) ; var melody = _planTune ( work , rng , ( plan : plan , harmony : harmony , range : ( low : 3 , high : 12 ) , ) ) ; if ( recipe . harmony . contains ( ' V7inv ' ) ) { melody = _resolveSevenths ( melody , harmony , plan ) ; } final sopranos = _chorusSoprano ( melody , harmony ) ; final voicings = _VoiceLeading ( tonic , _chorusSlots ( sopranos , harmony ) , romantic : romantic , ) . cheapestPath ( ) ; final voices = _chorusVoices ( sopranos , harmony , voicings , _chorusFrame ( plan , work . ticksPerMeasure ) , ) ; if ( romantic ) { for ( var k = 1 ; k < 4 ; k ++ ) { voices [ k ] = _tieCommonTones ( voices [ k ] ) ; } } return SightExercise ( step : step , tonic : tonic , right : [ voices [ 0 ] , voices [ 1 ] ] , left : [ voices [ 2 ] , voices [ 3 ] ] , texture : SightTexture . acompanhamento , harmony : harmony , meter : ' 4/4 ' , form : plan . form , systemBreaks : _breaksOf ( plan ) , fitStaves : recipe . unlocked . contains ( SightFeature . clefChange ) , ) ; }
```
B: lib/sight_reading/sight_pieces_phase4.dart:130 · _composeCascade · `SightExercise _composeCascade(_Setting setting)`
```dart
{ final ( : step , : recipe , : rng , : tonic ) = setting ; final minor = tonic . endsWith ( ' m ' ) ; final plan = _pieceSketch ( recipe , rng , minor : minor ) ; final work = _pieceStep ( step , recipe , tonic , durations : const [ 4 , 8 , 12 , 16 ] ) ; final harmony = sightProgression ( plan , recipe , rng , chordsPerBar : 2 ) ; var melody = _planTune ( work , rng , ( plan : plan , harmony : harmony , range : ( low : - 5 , high : 0 ) , ) ) ; if ( recipe . harmony . contains ( ' V7inv ' ) ) { melody = _resolveSevenths ( melody , harmony , plan ) ; } final barTicks = work . ticksPerMeasure ; final ctx = ( harmony : harmony , bars : plan . bars , barTicks : barTicks , barUnits : work . unitsPerMeasure , melody : melody , high : min ( recipe . rightRange . high , 14 ) , fromTop : rng . nextInt ( 2 ) , fall : 3 + rng . nextInt ( 2 ) , ) ; final right = _cascadeRight ( ctx ) ; final leftMelody = [ for ( final bar in melody ) [ for ( final f in bar ) _fig7 ( f , 7 ) ] , ] ; return SightExercise ( step : step , tonic : tonic , right : [ right ] , left : [ _voice ( leftMelody ) , _cascadeBass ( ctx ) ] , directions : _pieceDirections ( ( recipe : recipe , rng : rng , right : right , plan : plan , harmony : harmony , barTicks : barTicks , ) ) , texture : SightTexture . acompanhamento , harmony : harmony , meter : ' 4/4 ' , form : plan . form , systemBreaks : _breaksOf ( plan ) , fitStaves : recipe . unlocked . contains ( SightFeature . clefChange ) , ) ; }
```
<!-- sim=0.9560 a=de43d66a8724da981441e2c475546f56a67c982a8631f53f4c59cad32bcab160 b=5d36199bfee891f8b69cc12e25a25ca03ebe0f62dc1d8b509bd9f5808c062a3c -->

## Par 25
rótulo: ?
A: lib/hanon/hanon_broken_octaves.dart:172 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
B: lib/hanon/hanon_triple.dart:212 · whole · `PatternNote whole( int degree, int finger, { required int staff, bool chord = false, })`
```dart
=> PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , shownStaff : staff == 1 ? 2 : null , chord : chord , finger : finger , ) ;
```
<!-- sim=0.9575 a=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 b=3eaf285ab57f2464f48c114285a37c48d0eb32df0dfb43a0edc3ddc1a378da99 -->

## Par 26
rótulo: ?
A: lib/hanon/hanon_pairs.dart:168 · generateHanonPairs · `HanonPiece generateHanonPairs(HanonPairsExercise ex)`
```dart
=> HanonPiece ( sections : [ for ( var f = 0 ; f < hanonPairsFingerings . length ; f ++ ) HanonSection ( _fingering ( f ) , times : 2 , text : hanonPairsText ) , HanonSection ( _closing ( ) ) , ] , time : ex . time , beamUnits : 2 * kPatternDivisions , ) ;
```
B: lib/hanon/hanon_quads.dart:166 · generateHanonQuads · `HanonPiece generateHanonQuads(HanonQuadsExercise ex)`
```dart
=> HanonPiece ( sections : [ HanonSection ( _bars ( 1 , 4 ) , times : 2 , text : hanonQuadsText ) , HanonSection ( _bars ( 5 , 24 ) , times : 2 ) , HanonSection ( _closing ( ) ) , ] , time : ex . time , beamUnits : 2 * kPatternDivisions , ) ;
```
<!-- sim=0.9040 a=13bb2b74a92d0c0b5289b7aaa988313378d5c18f3bbcdf069e4d324465e1afb8 b=5092f19bee1763a356e58eca21f0cef8a7b93c95e52a7417409bfcfbfd8ad2e9 -->

## Par 27
rótulo: ?
A: lib/hanon/hanon_broken_octaves.dart:172 · whole · `PatternNote whole(Pitch pitch, int staff, {bool chord = false})`
```dart
=> PatternNote ( pitch : pitch , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : chord , ) ;
```
B: lib/hanon/hanon_octaves.dart:327 · half · `PatternNote half(Pitch pitch, int staff, {bool chord = false, int? finger})`
```dart
=> PatternNote ( pitch : pitch , ticks : 2 * kPatternDivisions , type : ' half ' , staff : staff , chord : chord , finger : finger , ) ;
```
<!-- sim=0.9509 a=f119b90df9a8b3a0fcb331f1b45eed43fb85b751aabe88c02f7bdcd6ef22eef4 b=f9932725022b92e627796060dccae51346b631bf72f033f37997e7ccfa41f06e -->

## Par 28
rótulo: ?
A: lib/professor/rotina_do_aluno_cubit.dart:229 · RotinaDoAlunoCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
B: lib/rotina/comentarios_da_semana_cubit.dart:234 · ComentariosDaSemanaCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
<!-- sim=1.0000 a=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d b=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d -->

## Par 29
rótulo: ?
A: lib/sight_reading/sight_pieces.dart:57 · _pieceStep · `SightStep _pieceStep( SightStep step, SightRecipe recipe, String tonic, { List<int> durations = const [4, 8], })`
```dart
=> SightStep ( level : step . level , sub : step . sub , hands : step . hands , durations : durations , patterns : const [ [ 1 , 2 , 3 ] , ] , bpm : step . bpm , label : step . label , high : recipe . rightRange . high , restChance : 0 , tonic : tonic , recipe : recipe , meter : ' 4/4 ' , ) ;
```
B: lib/sight_reading/sight_steps.dart:176 · SightStep.withRecipe · `SightStep withRecipe( SightRecipe recipe, { int? bpm, List<SightEndlessSection>? sections, })`
```dart
=> SightStep ( level : level , sub : sub , hands : hands , durations : durations , patterns : patterns , bpm : bpm ?? this . bpm , label : label , high : high , restChance : restChance , threeFour : threeFour , syncopated : syncopated , tonic : tonic , recipe : recipe , meter : meter , shortBars : shortBars , concertBpm : concertBpm , sections : sections ?? this . sections , layout : layout , ) ;
```
<!-- sim=0.9114 a=0041b877d7c5ddaefa9ab1842d3518336d4e5900dcfeb37c91dc70cabba0fd31 b=e804b51e71dde52ab6a2ac33e2c7f3dcd8948e87327d4ad3836650c4e87fb0c6 -->

## Par 30
rótulo: ?
A: lib/sight_reading/sight_textures.dart:1120 · _copy · `SightNote _copy( SightNote n, { Set<SightArticulation>? marks, SightSlur? slur, })`
```dart
=> SightNote ( n . ticks , tones : n . tones , tie : n . tie , tuplet : n . tuplet , grace : n . grace , longGrace : n . longGrace , ornament : n . ornament , marks : marks ?? n . marks , slur : slur ?? n . slur , cue : n . cue , ) ;
```
B: lib/sight_reading/sight_textures_phase4.dart:1057 · _untied · `SightNote _untied(SightNote n)`
```dart
=> SightNote ( n . ticks , tones : n . tones , tuplet : n . tuplet , grace : n . grace , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , ) ;
```
<!-- sim=0.9855 a=8b73a88c08323d28bec37604c870cf309479fac7ee44d6857bcd1bf3667805dc b=22f86a27a9ec58a2eb2fa6ae21c2bbcc9dda6c94d833bb99ae3c7a582f70d3e5 -->

## Par 31
rótulo: ?
A: lib/chord_play/chord_play_list.dart:68 · chordInFilter · `bool chordInFilter(MusicSongLine line, MusicFilter filter)`
```dart
{ final summary = line . summary ; return switch ( filter ) { MusicFilter . all => true , MusicFilter . serve => chordPlayServes ( summary ) , MusicFilter . notServe => summary . error == null && ! chordPlayServes ( summary ) , MusicFilter . failed => summary . error != null , } ; }
```
B: lib/music_track/music_list.dart:68 · musicInFilter · `bool musicInFilter(MusicSongLine line, MusicFilter filter)`
```dart
{ final s = line . summary ; return switch ( filter ) { MusicFilter . all => true , MusicFilter . serve => s . passes , MusicFilter . notServe => s . error == null && ! s . passes , MusicFilter . failed => s . error != null , } ; }
```
<!-- sim=0.8975 a=4b2cad24f7b9a9c72b45ced2c908449cc872f610fa40a28f2e9c1deb7c39306a b=e104394c2cfbfeaa01ead0092f430c7af4002de9e624c0f76faaaa2fed014575 -->

## Par 32
rótulo: ?
A: lib/sight_reading/sight_etudes_phase5b.dart:769 · shift · `SightNote shift(SightNote n)`
```dart
=> SightNote ( n . ticks , tones : [ for ( final t in n . tones ) SightTone ( t . degree + degrees , t . alter ) ] , tie : n . tie , tuplet : n . tuplet , grace : [ for ( final t in n . grace ) SightTone ( t . degree + degrees , t . alter ) ] , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , tremolo : n . tremolo , ) ;
```
B: lib/sight_reading/sight_textures_phase4.dart:1078 · _respellNote · `SightNote _respellNote(SightNote n, String from, String to, int staff)`
```dart
=> SightNote ( n . ticks , tones : [ for ( final t in n . tones ) _respellTone ( t , from , to , staff ) ] , tie : n . tie , tuplet : n . tuplet , grace : [ for ( final t in n . grace ) _respellTone ( t , from , to , staff ) ] , longGrace : n . longGrace , ornament : n . ornament , marks : n . marks , slur : n . slur , cue : n . cue , ) ;
```
<!-- sim=0.9524 a=f069a584a7f9ba77def14cb18541f970ac8ba72f3837efc3f673486add691132 b=5907763f4ac9f576011f7f99d349d2f62a6b7523c550510fdcc77158426391fc -->

## Par 33
rótulo: ?
A: lib/course/exercise/target_notes_rules.dart:15 · targetLabel · `String targetLabel(TargetNote target)`
```dart
=> switch ( target ) { TargetNote . one => ' fundamental ' , TargetNote . three => ' 3ª ' , TargetNote . five => ' 5ª ' , TargetNote . seven => ' 7ª ' , TargetNote . nine => ' 9ª ' , TargetNote . chordTone => ' nota do acorde ' , TargetNote . guideTone => ' 3ª ou 7ª ' , } ;
```
B: lib/course/exercise/target_notes_rules.dart:26 · targetPhrase · `String targetPhrase(TargetNote target)`
```dart
=> switch ( target ) { TargetNote . one => ' a fundamental ' , TargetNote . three => ' a 3ª ' , TargetNote . five => ' a 5ª ' , TargetNote . seven => ' a 7ª ' , TargetNote . nine => ' a 9ª ' , TargetNote . chordTone => ' uma nota do acorde ' , TargetNote . guideTone => ' a 3ª ou a 7ª ' , } ;
```
<!-- sim=0.9928 a=7de3840cf784ef09b64a9d704292a7a03426c815cc6764fa25a82a37b3bd58af b=87a61400cb55b682379f7241362626dcc04cc69bcf2741ae39aa911b3237e416 -->

## Par 34
rótulo: ?
A: lib/rotina/rotina_alvo.dart:309 · textoDoNivelNoRelatorio · `String? textoDoNivelNoRelatorio(RotinaAlvo alvo, String? passoAlcancado)`
```dart
=> switch ( alvo ) { AlvoDeTrilha ( : final passo ) when passoAlcancado != null && passoAlcancado != passo => ' Começou no  $ passo  · chegou ao  $ passoAlcancado ' , _ => null , } ;
```
B: lib/rotina/rotina_alvo.dart:319 · textoDoNivelParaOAluno · `String? textoDoNivelParaOAluno(RotinaAlvo alvo, String? passoAlcancado)`
```dart
=> switch ( alvo ) { AlvoDeTrilha ( : final passo ) when passoAlcancado != null && passoAlcancado != passo => ' A partir do  $ passo  · você chegou ao  $ passoAlcancado ' , AlvoDeTrilha ( : final passo ) => ' A partir do  $ passo ' , _ => null , } ;
```
<!-- sim=0.9478 a=6a89f6ca7b20f8d295bdcb8f8f070265ed8e03fe9c65ea99b0bf75436fe15a01 b=bc369880d92ef96018f156bbecb6215038367762cba256425386f6e5fa945922 -->

## Par 35
rótulo: ?
A: lib/course/ui/question/question_notes.dart:50 · wrongNoteOf · `Widget wrongNoteOf(String message)`
```dart
{ return Builder ( builder : ( context ) { final t = context . zt ; return Padding ( padding : EdgeInsets . only ( top : t . space . xs ) , child : Text ( message , textAlign : TextAlign . center , style : t . text . label . copyWith ( color : t . colors . bad ) , ) , ) ; } , ) ; }
```
B: lib/course/ui/question/question_notes.dart:67 · chordNoteText · `Widget chordNoteText(String text)`
```dart
{ return Builder ( builder : ( context ) { final t = context . zt ; return Padding ( padding : EdgeInsets . only ( top : t . space . m ) , child : Text ( text , textAlign : TextAlign . center , style : t . text . label . copyWith ( color : t . colors . bad ) , ) , ) ; } , ) ; }
```
<!-- sim=0.9528 a=c71cc3ff526e1f855cc3695d3708772f04fcd68f7ee3b72ca9d0a1a1b402b2ca b=f6b130a8512979e36af7d2455eb16887b9f799ab86fc7691f80626742d8eb1ea -->

## Par 36
rótulo: ?
A: lib/hanon/hanon_pivot.dart:220 · _hold · `List<PatternNote> _hold( List<int> degrees, _Length length, { required bool right, int? shownStaff, })`
```dart
=> [ for ( final ( i , degree ) in degrees . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : length . ticks , type : ' half ' , dots : length . dots , staff : right ? 1 : 2 , chord : i > 0 , shownStaff : shownStaff , ) , ] ;
```
B: lib/hanon/hanon_stretch.dart:223 · whole · `List<PatternNote> whole(List<(int degree, int finger)> chord, int staff)`
```dart
=> [ for ( final ( i , ( degree , finger ) ) in chord . indexed ) PatternNote ( pitch : hanonPitch ( degree ) , ticks : 4 * kPatternDivisions , type : ' whole ' , staff : staff , chord : i > 0 , finger : finger , ) , ] ;
```
<!-- sim=0.9019 a=b2306ebff0a48dfa59b3aa70994fe2bec0cefb40fac14cacfcb3c39ed62f92c9 b=c53cc3f80167da0e2e03e5e555eea2858181d58a6be6e861e464bae35f52e146 -->

## Par 37
rótulo: ?
A: lib/professor/alunos_do_professor_cubit.dart:110 · AlunosDoProfessorCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
B: lib/professor/subir_partitura_cubit.dart:188 · SubirPartituraCubit._avisar · `void _avisar(String texto)`
```dart
{ if ( isClosed ) return ; emit ( state . copyWith ( mensagem : MensagemDeTela ( texto , ( state . mensagem ?. serie ?? 0 ) + 1 ) , ) , ) ; }
```
<!-- sim=1.0000 a=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d b=3ace667c64869f22a655513d7267d9ec36c51840f47f706e5d2a655cdf0d678d -->

## Par 38
rótulo: ?
A: lib/chords/chord_generator.dart:126 · _root · `ChordTarget _root(ChordSymbol symbol, {String? caption})`
```dart
=> ChordTarget ( symbol : symbol , hands : ChordHands . right , bass : symbol . root , example : _voicing ( symbol , 0 ) , caption : caption , ) ;
```
B: lib/chords/chord_generator.dart:143 · _bassLeft · `ChordTarget _bassLeft(ChordSymbol symbol, int bass, {String? caption})`
```dart
{ final chord = _voicing ( ChordSymbol ( symbol . root , symbol . quality ) , 0 ) ; final lift = chord . first < kMiddleC ? 12 : 0 ; return ChordTarget ( symbol : symbol , hands : ChordHands . both , bass : bass , example : [ 36 + bass , for ( final n in chord ) n + lift ] , caption : caption , ) ; }
```
<!-- sim=0.8654 a=e4e5b2bd067f94e3bd85b3124c725c5874b1133225c396b02b3176bac351c12b b=39267d7b2985f0a03d1fce4fd6283e0a1ae792fe2e1c941f2940546deaac57e6 -->

## Par 39
rótulo: ?
A: lib/sight_reading/sight_textures.dart:1302 · _TieMelody._next · `_Fig? _next(int m, int i)`
```dart
{ var k = i + 1 ; for ( var bar = m ; bar < bars . length ; bar ++ ) { for ( ; k < bars [ bar ] . length ; k ++ ) { if ( ! bars [ bar ] [ k ] . isRest ) return bars [ bar ] [ k ] ; } k = 0 ; } return null ; }
```
B: lib/sight_reading/sight_textures_phase4.dart:279 · _soundingBefore · `_Fig? _soundingBefore(List<List<_Fig>> bars, int m, int i)`
```dart
{ for ( var b = m ; b >= 0 ; b -- ) { for ( var k = ( b == m ? i : bars [ b ] . length ) - 1 ; k >= 0 ; k -- ) { if ( ! bars [ b ] [ k ] . isRest ) return bars [ b ] [ k ] ; } } return null ; }
```
<!-- sim=0.9307 a=0c4bba0eba34ace1bcea4ae6b718f7ef809686d264cd3597f819a4254802afb1 b=188f2ae63ce0d17868fa03b6f807304cced365972ae32988a3a82c5e3b0e5642 -->

## Par 40
rótulo: ?
A: lib/music_track/music_collection_flow.dart:56 · openMusicListen · `Future<void> openMusicListen( BuildContext context, CourseScreenDeps deps, ExerciseSource source, )`
```dart
=> Navigator . of ( context ) . push < void > ( MaterialPageRoute < void > ( builder : ( _ ) => ExerciseScreen . source ( source : source , deps : deps ) , ) , ) ;
```
B: lib/rotina/abrir/abrir_item.dart:167 · _abrirTela · `Future<void> _abrirTela( BuildContext context, ExerciseSource fonte, CourseScreenDeps deps, )`
```dart
=> Navigator . of ( context ) . push < void > ( MaterialPageRoute < void > ( builder : ( _ ) => ExerciseScreen . source ( source : fonte , deps : deps ) , ) , ) ;
```
<!-- sim=0.9729 a=66a357e524328525cd03499905775623b9c89c1888b51597bfd1a961773c9dfa b=1e66f9f47b132ab0b7ca7a9a4be406f9aefe94d28a23ac068a6a0b2da3ed7724 -->
