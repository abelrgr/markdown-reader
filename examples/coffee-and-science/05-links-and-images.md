# Links and images

![Roast curve](img/roast.svg)

- [External link](https://www.rust-lang.org) — opens in the browser.
- [Anchor in this document](#security)
- [Another note](04-code.md)
- [File that does not exist](missing.md)

## Security

Document HTML is cleaned before it is shown:

<script>alert("does not run")</script>

<img src="x" onerror="alert('neither does this')">

[javascript](javascript:alert(1))

<details>
<summary>Allowed HTML</summary>

The `details`, `kbd`, `mark`, `sub` and `sup` elements work: H<sub>2</sub>O, x<sup>2</sup>.

</details>
