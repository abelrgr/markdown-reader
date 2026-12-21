# Code

```rust
use std::fs;

/// Counts the words in a file.
fn count(path: &str) -> std::io::Result<usize> {
    let text = fs::read_to_string(path)?;
    Ok(text.split_whitespace().count())
}
```

```python
def extraction_yield(tds: float, beverage: float, dose: float) -> float:
    """Extraction percentage."""
    return tds * beverage / dose  # 18–22 % is ideal
```

```toml
[profile]
name = "Ethiopia washed"
charge_c = 200     # charge temperature
development = 0.22 # 22 % of the total time
```

```json
{ "origin": "Ethiopia", "altitude": 2100, "washed": true }
```

```bash
cargo run --release -- notes/
```

```
A block without a language: a very long line that checks how code blocks wrap when the option is turned on in the app's settings.
```

```unknown-language
<script>alert("this is shown as text")</script>
```
