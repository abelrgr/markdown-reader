---
title: The Third Wave of Coffee
date: 2027-04-01
tags: [coffee, talk, slides]
---

# The Third Wave of Coffee

*From commodity to craft, in twelve slides*

Opening-day talk · 2027-04-01

---

## Why talk about waves?

- Coffee culture changed in three broad movements
- Each wave reacted to the one before
- The names are loose, but the shifts were real
- Today we are somewhere at the end of the third

---

## The first wave

- Coffee becomes a household staple
- Pre-ground, vacuum-packed, sold in tins
- Convenience over flavour
- Instant coffee arrives and wins the kitchen

---

## The second wave

- Coffee as an *experience* and a place
- Espresso drinks spread worldwide
- Dark roasts, big cups, flavoured syrups
- The café becomes the "third place" between home and work

---

## The third wave

- Coffee as a craft product, like wine
- Origin, farm, variety and process on the label
- Lighter roasts that show the bean, not the roaster
- Brewing by weight, timer and thermometer

See [[Origins and Varieties]] for the places behind the labels.

---

## Three waves compared

| Wave   | Focus       | Typical roast | Typical drink     |
|--------|-------------|---------------|-------------------|
| First  | Convenience | Medium-dark   | Drip, instant     |
| Second | Experience  | Dark          | Latte, cappuccino |
| Third  | Origin      | Light-medium  | Pour-over, flat white |

---

## It starts at the farm

![Every bean travels the same curve in the roaster](../coffee-and-science/img/roast.svg)

---

## The supply chain

```mermaid
flowchart LR
    F[Farmer] --> M[Washing station]
    M --> E[Exporter]
    E --> I[Importer]
    I --> R[Roaster]
    R --> C[Café]
    C --> Y((You))
```

Direct trade tries to shorten this chain.

---

## Measuring the cup

$$
\text{EY} = \frac{\text{TDS} \times m_{\text{beverage}}}{m_{\text{dose}}}
$$

- Target: 18–22 %
- Details in [[Extraction Science]]

---

## A recipe is just data

```python
recipe = {"dose_g": 15, "water_g": 250, "temp_c": 94, "time": "3:00"}
ratio = recipe["water_g"] / recipe["dose_g"]   # 16.7
```

Full recipes: [[Brewing Methods#Pour-over]]

---

## A word from a farmer

> "People used to ask me how many bags I had. Now some of them ask me which hillside the coffee came
> from. That question changed my life more than the price did."

— a coffee grower, in conversation

---

## Criticisms

- Can feel exclusive or intimidating
- Prices that many people cannot afford
- Higher prices do not always reach the farm
- Jargon: see [[Glossary|the glossary]]

---

## What comes next?

- Fine robusta and climate-resilient varieties
- Traceability that reaches the farmer's income
- Good coffee that does not need a lecture

---

## Thank you

Questions? Coffee is on the house until 10:00.

[[Index|Back to the handbook]] · [[Cafe Opening Plan]]
