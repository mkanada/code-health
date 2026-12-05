// Cópia literal de parseLines (duplicação literal, P05).
Map<String, String> parseLinesCopia(String texto) {
  final saida = <String, String>{};
  for (final bruta in texto.split('\n')) {
    final linha = bruta.trim();
    if (linha.isEmpty) {
      continue;
    }
    if (linha.startsWith('#')) {
      continue;
    }
    final partes = linha.split('=');
    if (partes.length != 2) {
      continue;
    }
    final chave = partes[0].trim();
    var valor = partes[1].trim();
    if (chave.isEmpty) {
      continue;
    }
    if (valor.startsWith("'") && valor.endsWith("'") && valor.length >= 2) {
      valor = valor.substring(1, valor.length - 1);
    }
    saida[chave] = valor;
  }
  return saida;
}
