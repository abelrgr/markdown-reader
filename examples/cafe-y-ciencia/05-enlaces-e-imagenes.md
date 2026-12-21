# Enlaces e imágenes

![Curva de tueste](img/tueste.svg)

- [Enlace externo](https://www.rust-lang.org) — se abre en el navegador.
- [Ancla en este documento](#seguridad)
- [Otra nota](04-codigo.md)
- [Archivo que no existe](no-existe.md)

## Seguridad

El HTML de los documentos se limpia antes de mostrarlo:

<script>alert("no se ejecuta")</script>

<img src="x" onerror="alert('tampoco')">

[javascript](javascript:alert(1))

<details>
<summary>HTML permitido</summary>

Los elementos `details`, `kbd`, `mark`, `sub` y `sup` funcionan: H<sub>2</sub>O, x<sup>2</sup>.

</details>
