import 'a.dart';

void main(List<String> args) {
  final linhas = parseLines('a=1\nb=2\n# comentario\n');
  print(linhas);
}
