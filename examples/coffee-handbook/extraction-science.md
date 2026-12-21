---
title: Extraction Science
date: 2026-12-21
tags: [coffee, science, math]
---

# Extraction Science

Brewing coffee is a solid–liquid extraction: water dissolves some of the material in the ground coffee
and carries it away. Roughly thirty percent of the mass of a roasted bean can be dissolved at all. Of
that, we want somewhere between two thirds and three quarters in the cup. Take too little and the coffee
is sour and hollow, because the acids dissolve first and the sugars and heavier compounds have not yet
caught up. Take too much and the cup turns bitter and astringent, because the last things to dissolve are
the least pleasant.

This note puts numbers on that intuition. It uses a handful of formulas, two diagrams and a little code.
Words in italics are defined in [[Glossary|the glossary]], and every method mentioned here is described in
[[Brewing Methods]].

## Two numbers that describe a cup

### Strength

*Strength* is how concentrated the coffee is. It is measured as total dissolved solids, or TDS: the
mass of dissolved material as a percentage of the mass of the drink.

$$
\text{TDS} = \frac{m_{\text{dissolved}}}{m_{\text{beverage}}} \times 100\,\%
$$

Most filter coffee falls between 1.15 % and 1.45 % TDS. Espresso is far stronger, typically 8 % to 12 %.
Cafés measure TDS with a refractometer, which reads how much a drop of coffee bends light; the
[[Cafe Opening Plan]] budgets for one.

### Extraction yield

*Extraction yield* (EY) is how much of the dry coffee ended up in the cup:

$$
\text{EY} = \frac{\text{TDS} \times m_{\text{beverage}}}{m_{\text{dose}}}
$$

For example, 15 g of coffee brewed into a cup of 225 g at 1.35 % TDS gives
$\text{EY} = 1.35 \times 225 / 15 \approx 20.3\,\%$. A yield between roughly 18 % and 22 % is the
traditional target, though modern light roasts often taste best a little higher.

Strength and yield are independent. You can make a weak, well-extracted cup (too much water) or a
strong, under-extracted one (too short a brew). The classic way to show this is a *brewing control
chart* with yield on one axis and strength on the other, and the ratio drawn as diagonal lines across it.

### The ratio connects them

For a percolation brew, the beverage mass is the water poured minus what the grounds retain. If $R$ is
the ratio of water to coffee and $k$ is the grams of water held back by each gram of coffee (about 2 for
paper filters), then

$$
m_{\text{beverage}} \approx m_{\text{dose}}\,(R - k)
\quad\Longrightarrow\quad
\text{TDS} \approx \frac{\text{EY}}{R - k}.
$$

So at a ratio of 1:16, a yield of 20 % gives a TDS near $20 / 14 \approx 1.43\,\%$.

## What controls the rate of extraction

### Temperature

Dissolution speeds up with temperature, and the speed of the chemical reactions that happen during
brewing follows, approximately, the Arrhenius equation:

$$
k(T) = A \, e^{-E_a / (R\,T)}
$$

where $k$ is the rate constant, $A$ a pre-exponential factor, $E_a$ the activation energy, $R$ the gas
constant ($8.314\ \text{J mol}^{-1}\,\text{K}^{-1}$) and $T$ the absolute temperature in kelvin. The
ratio of rates at two temperatures is

$$
\frac{k(T_2)}{k(T_1)} = \exp\!\left[\frac{E_a}{R}\left(\frac{1}{T_1} - \frac{1}{T_2}\right)\right].
$$

Going from 85 °C to 95 °C (358 K to 368 K) with a modest activation energy of 30 kJ/mol speeds things up
by about 31 %. That is why the [[Brewing Methods#AeroPress|AeroPress]] can afford cooler water: it
compensates with agitation and a finer grind.

### Particle size and surface area

A sphere of diameter $d$ has surface area $\pi d^2$ and volume $\tfrac{1}{6}\pi d^3$, so the surface per
unit volume is

$$
\frac{S}{V} = \frac{6}{d}.
$$

Halving the particle size doubles the surface exposed to water. Grinding finer is therefore the strongest
lever for extraction, which is why every troubleshooting table starts with "adjust the grind". Real coffee
grounds are not spheres and not all the same size: a grinder produces a *bimodal* distribution with a main
peak and a population of very small *fines*. Fines extract almost instantly and can clog a filter; large
*boulders* barely extract at all. Better grinders narrow the distribution.

### Contact time and diffusion

Inside each particle, dissolved compounds have to diffuse out to the surface. A crude model treats the
remaining extractable mass $M(t)$ as decaying exponentially:

$$
M(t) = M_0 \, e^{-t/\tau}, \qquad \tau \propto \frac{d^2}{D},
$$

where $D$ is the diffusion coefficient. The time constant grows with the *square* of the particle size,
which is why cold brew, with coarse grounds and a small $D$, needs hours rather than minutes.

### Agitation

Stirring, swirling and turbulent pouring all thin the layer of saturated water around each particle, so
fresh water reaches the surface sooner. Agitation is why two people using the same
[[Brewing Methods#Pour-over|pour-over]] recipe get different cups.

### Water chemistry

Water is not a neutral solvent. Magnesium and calcium ions help pull certain flavour compounds out of the
grounds, while bicarbonate buffers acidity. Too little bicarbonate and the coffee is sharp; too much and it
is flat and chalky. A common target is a general hardness of about 50 to 75 mg/L as CaCO₃ and an
alkalinity of about 40 mg/L.

| Water          | Hardness mg/L | Alkalinity mg/L | Typical result             |
|----------------|--------------:|----------------:|----------------------------|
| Distilled      |             0 |               0 | Flat, sour, lifeless       |
| Soft tap       |            30 |              20 | Bright, sometimes sharp    |
| Target         |            68 |              40 | Balanced                   |
| Hard tap       |           180 |             150 | Dull, chalky               |
| Mineral (spa)  |           300 |             250 | Muted, bitter              |

### Roast degree and solubility

Roasting breaks down the cell walls of the bean and turns sugars and acids into hundreds of new compounds.
The longer and hotter the roast, the more brittle and porous the bean becomes, and the more easily it gives
up what it contains. A dark roast can reach the same yield as a light roast with cooler water, a coarser
grind or a shorter time. This is why one recipe rarely suits every coffee: a light Kenyan from the
[[Roasting Journal]] may need 96 °C and a fine grind to taste sweet, while a dark Brazilian blend tastes
harsh at anything above 90 °C.

Light roasts also absorb water more slowly at the start of a brew, which makes the bloom more important
for them. Fresh coffee releases more carbon dioxide, and the gas competes with water for space in the
pores of each particle.[^co2] Waiting a few days after roasting lets most of it escape.

## The brew as a process

The flowchart below is the decision loop a barista runs when dialling in, whatever the method.

```mermaid
flowchart TD
    A[Brew with the recipe] --> B{Taste}
    B -- Sour, thin --> C[Under-extracted]
    B -- Bitter, dry --> D[Over-extracted]
    B -- Sweet, balanced --> E[Keep the recipe]
    C --> F[Grind finer or raise temperature]
    D --> G[Grind coarser or shorten time]
    F --> A
    G --> A
    E --> H[Measure TDS and record EY]
```

And here is what happens, in order, during a single pour-over:

```mermaid
sequenceDiagram
    participant K as Kettle
    participant B as Coffee bed
    participant F as Filter
    participant C as Carafe
    K->>B: Bloom pour (2× dose)
    B-->>K: CO₂ escapes, bed swells
    K->>B: Main pours in spirals
    B->>B: Acids dissolve, then sugars
    B->>F: Brew percolates down
    F->>C: Filtered coffee drips
    Note over B,F: Fines migrate and may clog the paper
    K->>B: Final pour and swirl
    F->>C: Drawdown ends
```

## Computing a brew

### Python

A small helper that turns a target into a recipe, and a measurement into a yield:

```python
from dataclasses import dataclass

RETENTION = 2.0  # grams of water held back per gram of coffee


@dataclass
class Brew:
    dose_g: float
    water_g: float

    @property
    def ratio(self) -> float:
        return self.water_g / self.dose_g

    @property
    def beverage_g(self) -> float:
        return self.water_g - RETENTION * self.dose_g

    def extraction_yield(self, tds_percent: float) -> float:
        return tds_percent * self.beverage_g / self.dose_g


def recipe_for(cups: int, cup_ml: int = 250, ratio: float = 16.0) -> Brew:
    water = cups * cup_ml + RETENTION * cups * cup_ml / ratio
    return Brew(dose_g=round(water / ratio, 1), water_g=round(water))


if __name__ == "__main__":
    brew = recipe_for(cups=2)
    print(f"{brew.dose_g} g coffee, {brew.water_g} g water, 1:{brew.ratio:.1f}")
    print(f"EY at 1.38 % TDS: {brew.extraction_yield(1.38):.1f} %")
```

### Rust

The same calculation in Rust, with the ratio check the app's own tests might use:

```rust
const RETENTION: f64 = 2.0;

#[derive(Debug, Clone, Copy)]
struct Brew {
    dose_g: f64,
    water_g: f64,
}

impl Brew {
    fn ratio(self) -> f64 {
        self.water_g / self.dose_g
    }

    fn beverage_g(self) -> f64 {
        self.water_g - RETENTION * self.dose_g
    }

    fn extraction_yield(self, tds_percent: f64) -> f64 {
        tds_percent * self.beverage_g() / self.dose_g
    }
}

fn main() {
    let brew = Brew { dose_g: 15.0, water_g: 250.0 };
    let ey = brew.extraction_yield(1.35);
    println!("1:{:.1} → EY {:.1} %", brew.ratio(), ey);
    assert!((18.0..=22.0).contains(&ey), "outside the classic window");
}
```

## Putting it together

| Variable          | Raise it to…          | Side effect                         |
|-------------------|-----------------------|-------------------------------------|
| Grind fineness    | extract more          | slower flow, more fines             |
| Temperature       | extract more          | more bitterness from dark roasts    |
| Contact time      | extract more          | more body, risk of harshness        |
| Agitation         | extract more, evenly  | can clog paper filters              |
| Ratio (water)     | weaken the cup        | slightly higher yield               |
| Water hardness    | extract more          | less clarity above the target       |

Nothing in this note replaces tasting. The numbers are a map, and the map is useful mostly for knowing
which direction to walk after the cup tells you that you are lost. For the roaster's side of the same
story — how roast degree changes solubility — see the [[Roasting Journal]]. For a gentler introduction
to every term used here, see the [[Glossary#Extraction|glossary entry on extraction]].

[Back to the handbook index](index.md)

[^co2]: A freshly roasted bean holds several millilitres of carbon dioxide per gram. Roughly half of it
    leaves in the first week. Ground coffee loses most of the rest within an hour, which is one more
    reason to grind just before brewing.
