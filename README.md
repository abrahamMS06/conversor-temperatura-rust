# Conversor de temperatura (Rust)

CLI sencilla en Rust que convierte temperaturas entre Celsius (°C), Fahrenheit (°F) y Kelvin (K).

## Qué hace

Recibe un valor numérico, una unidad de origen y una unidad de destino, y muestra el resultado convertido en la terminal.

## Requisitos

- [Rust](https://www.rust-lang.org/tools/install) (incluye `cargo` y `rustc`). Probado con Rust 1.100+.
- En Windows, para compilar con la toolchain MSVC se necesita Visual Studio Build Tools (C++). Alternativamente funciona con la toolchain GNU (`stable-x86_64-pc-windows-gnu`) y MinGW.

## Cómo ejecutarlo (paso a paso)

1. Abre una terminal en la carpeta del proyecto:
   ```bash
   cd conversor-temperatura-rust
   ```
2. Compila y ejecuta con Cargo:
   ```bash
   cargo run -- 100 C F
   ```
3. Verás el resultado en la terminal.

### Ejemplos (con resultados esperados)

```bash
cargo run -- 100 C F
# 100 °C = 212.00 °F

cargo run -- 32 F C
# 32 °F = 0.00 °C

cargo run -- 0 C K
# 0 °C = 273.15 K

cargo run -- 273.15 K C
# 273.15 K = 0.00 °C
```

## Cómo probar

Ejecuta las pruebas unitarias incluidas:

```bash
cargo test
```

Resultado esperado: 5 pruebas pasan (`celsius_a_fahrenheit`, `fahrenheit_a_celsius`, `celsius_a_kelvin`, `kelvin_a_celsius`, `unidad_invalida`).

## Estructura de archivos

```text
conversor-temperatura-rust/
├── Cargo.toml      # Configuración del paquete Rust
├── Cargo.lock      # Versiones bloqueadas (generado por Cargo)
├── .gitignore      # Archivos a ignorar (target/, etc.)
├── LICENSE         # Licencia MIT
├── README.md       # Este archivo
└── src/
    └── main.rs     # Código fuente (conversión + pruebas)
```

## Posibles mejoras

- Aceptar nombres largos de unidades (`celsius`, `fahrenheit`, `kelvin`).
- Modo interactivo (leer desde stdin si no hay argumentos).
- Soporte para más unidades (Rankine, Réaumur).
- Publicar como binario descargable.

## Licencia

MIT. Consulta el archivo `LICENSE`.
