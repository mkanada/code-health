// Boilerplate que parece duplicação mas não é (P12/P13 devem ignorar).
class Modelo {
  final String nome;
  final int idade;

  const Modelo({required this.nome, required this.idade});

  Modelo copyWith({String? nome, int? idade}) {
    return Modelo(
      nome: nome ?? this.nome,
      idade: idade ?? this.idade,
    );
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Modelo && nome == other.nome && idade == other.idade;

  @override
  int get hashCode => nome.hashCode ^ idade.hashCode;

  Map<String, Object?> toJson() => {'nome': nome, 'idade': idade};

  factory Modelo.fromJson(Map<String, Object?> json) => Modelo(
        nome: json['nome']! as String,
        idade: json['idade']! as int,
      );

  @override
  String toString() => 'Modelo(nome: $nome, idade: $idade)';
}
