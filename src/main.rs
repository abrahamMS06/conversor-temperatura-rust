use std::env;

/// Convierte una temperatura entre Celsius (C), Fahrenheit (F) y Kelvin (K).
/// Uso: conversor_temperatura <valor> <desde> <hacia>
/// Ejemplo: conversor_temperatura 100 C F
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Uso: {} <valor> <desde> <hacia>", args[0]);
        eprintln!("Unidades: C (Celsius), F (Fahrenheit), K (Kelvin)");
        eprintln!("Ejemplo: {} 100 C F", args[0]);
        std::process::exit(1);
    }

    let valor: f64 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: '{}' no es un número válido.", args[1]);
            std::process::exit(1);
        }
    };

    let desde = args[2].to_uppercase();
    let hacia = args[3].to_uppercase();

    let celsius = match a_celsius(valor, &desde) {
        Some(c) => c,
        None => {
            eprintln!("Error: unidad de origen '{}' no válida. Usa C, F o K.", desde);
            std::process::exit(1);
        }
    };

    let resultado = match desde_celsius(celsius, &hacia) {
        Some(r) => r,
        None => {
            eprintln!("Error: unidad de destino '{}' no válida. Usa C, F o K.", hacia);
            std::process::exit(1);
        }
    };

    let simbolo_desde = simbolo(&desde);
    let simbolo_hacia = simbolo(&hacia);

    println!("{} {} = {:.2} {}", formatear(valor), simbolo_desde, resultado, simbolo_hacia);
}

fn a_celsius(valor: f64, unidad: &str) -> Option<f64> {
    match unidad {
        "C" => Some(valor),
        "F" => Some((valor - 32.0) * 5.0 / 9.0),
        "K" => Some(valor - 273.15),
        _ => None,
    }
}

fn desde_celsius(celsius: f64, unidad: &str) -> Option<f64> {
    match unidad {
        "C" => Some(celsius),
        "F" => Some(celsius * 9.0 / 5.0 + 32.0),
        "K" => Some(celsius + 273.15),
        _ => None,
    }
}

fn simbolo(unidad: &str) -> &str {
    match unidad {
        "C" => "°C",
        "F" => "°F",
        "K" => "K",
        _ => unidad,
    }
}

fn formatear(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{:.0}", n)
    } else {
        format!("{}", n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_a_fahrenheit() {
        let c = a_celsius(100.0, "C").unwrap();
        let f = desde_celsius(c, "F").unwrap();
        assert!((f - 212.0).abs() < 0.001);
    }

    #[test]
    fn fahrenheit_a_celsius() {
        let c = a_celsius(32.0, "F").unwrap();
        assert!((c - 0.0).abs() < 0.001);
    }

    #[test]
    fn celsius_a_kelvin() {
        let c = a_celsius(0.0, "C").unwrap();
        let k = desde_celsius(c, "K").unwrap();
        assert!((k - 273.15).abs() < 0.001);
    }

    #[test]
    fn kelvin_a_celsius() {
        let c = a_celsius(273.15, "K").unwrap();
        assert!((c - 0.0).abs() < 0.001);
    }

    #[test]
    fn unidad_invalida() {
        assert!(a_celsius(10.0, "X").is_none());
        assert!(desde_celsius(10.0, "X").is_none());
    }
}
