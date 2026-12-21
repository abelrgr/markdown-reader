# Código

```rust
use std::fs;

/// Cuenta las palabras de un archivo.
fn contar(ruta: &str) -> std::io::Result<usize> {
    let texto = fs::read_to_string(ruta)?;
    Ok(texto.split_whitespace().count())
}
```

```python
def rendimiento(tds: float, bebida: float, dosis: float) -> float:
    """Porcentaje de extracción."""
    return tds * bebida / dosis  # 18–22 % es lo ideal
```

```toml
[perfil]
nombre = "Etiopía lavado"
carga_c = 200      # temperatura de carga
desarrollo = 0.22  # 22 % del tiempo total
```

```json
{ "origen": "Etiopía", "altitud": 2100, "lavado": true }
```

```bash
cargo run --release -- notas/
```

```
Bloque sin lenguaje: una línea muy larga que sirve para comprobar el ajuste de línea de los bloques de código cuando la opción está activada en los ajustes de la aplicación.
```

```lenguaje-desconocido
<script>alert("esto se muestra como texto")</script>
```
