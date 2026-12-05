/// Função grande de propósito (~120 linhas, muitos if/match).
/// Serve de alvo para `largest_units` e clippy (`cognitive_complexity`) no P04/P06.
pub fn classifica(valor: i32) -> &'static str {
    if valor < 0 {
        return "negativo";
    }
    if valor == 0 {
        return "zero";
    }
    let faixa = match valor {
        1..=10 => "pequeno",
        11..=20 => "medio-baixo",
        21..=30 => "medio",
        31..=40 => "medio-alto",
        41..=50 => "grande",
        51..=60 => "muito-grande",
        61..=70 => "enorme",
        71..=80 => "gigante",
        81..=90 => "colossal",
        _ => "astronomico",
    };
    if valor % 2 == 0 {
        if valor % 3 == 0 {
            if valor % 5 == 0 {
                return "par-mult-30";
            } else if valor > 50 {
                return "par-grande-mult-6";
            } else {
                return "par-mult-6";
            }
        } else if valor % 7 == 0 {
            if valor > 70 {
                return "par-grande-mult-14";
            } else {
                return "par-mult-14";
            }
        } else if valor % 11 == 0 {
            return "par-mult-22";
        } else if valor % 13 == 0 {
            return "par-mult-26";
        } else if valor % 17 == 0 {
            return "par-mult-34";
        } else if valor % 19 == 0 {
            return "par-mult-38";
        } else if valor % 23 == 0 {
            return "par-mult-46";
        } else if valor % 29 == 0 {
            return "par-mult-58";
        } else {
            return "par-simples";
        }
    } else if valor % 3 == 0 {
        if valor % 5 == 0 {
            return "impar-mult-15";
        } else if valor > 60 {
            return "impar-grande-mult-3";
        } else {
            return "impar-mult-3";
        }
    } else if valor % 5 == 0 {
        if valor > 80 {
            return "impar-grande-mult-5";
        } else {
            return "impar-mult-5";
        }
    } else if valor % 7 == 0 {
        return "impar-mult-7";
    } else if valor % 11 == 0 {
        return "impar-mult-11";
    } else if valor % 13 == 0 {
        return "impar-mult-13";
    } else if valor % 17 == 0 {
        return "impar-mult-17";
    } else if valor % 19 == 0 {
        if valor > 90 {
            return "impar-grande-mult-19";
        } else {
            return "impar-mult-19";
        }
    } else if valor % 23 == 0 {
        return "impar-mult-23";
    } else if valor % 29 == 0 {
        return "impar-mult-29";
    } else if valor % 31 == 0 {
        if valor % 2 == 1 {
            if valor > 31 {
                return "impar-grande-mult-31";
            }
            return "impar-mult-31";
        }
        return "impar-mult-31";
    } else if valor % 37 == 0 {
        return "impar-mult-37";
    } else if valor > 100 {
        if valor % 41 == 0 {
            return "impar-grande-mult-41";
        } else if valor % 43 == 0 {
            return "impar-grande-mult-43";
        } else {
            return "impar-grande-simples";
        }
    }
    if faixa == "astronomico" && valor % 2 == 1 {
        if valor % 3 == 1 {
            return "astronomico-resto-1";
        } else if valor % 3 == 2 {
            return "astronomico-resto-2";
        }
        return "astronomico-impar";
    }
    match faixa {
        "pequeno" => "faixa-pequena",
        "medio-baixo" => "faixa-media-baixa",
        "medio" => "faixa-media",
        "medio-alto" => "faixa-media-alta",
        "grande" => "faixa-grande",
        "muito-grande" => "faixa-muito-grande",
        "enorme" => "faixa-enorme",
        "gigante" => "faixa-gigante",
        "colossal" => "faixa-colossal",
        _ => "faixa-maxima",
    }
}
