---
title: The Coffee Handbook
date: 2026-12-21
tags: [coffee, handbook, index]
---

# The Coffee Handbook

This handbook is a small, interlinked library about coffee: how to brew it, how to roast it, where it
grows, why it tastes the way it does, and what it takes to serve it to strangers for a living. Each note
stands on its own, but the notes lean on each other constantly. A term you meet in one place is defined
in the [[Glossary]], a number you see in a recipe is explained in [[Extraction Science]], and a bean you
roast in the [[Roasting Journal]] has its family history told in [[Origins and Varieties]].

Read it in any order. If you are new to coffee, the suggested path below is a gentle one. If you already
know your way around a grinder, jump straight to whatever you are curious about and follow the links
outward.

> [!TIP]
> Words in double square brackets are links between notes. Hover one to preview it, or open the
> backlinks panel to see every note that points to the one you are reading.

## How the handbook is organised

The notes fall into three rough groups: *practice*, *background* and *projects*.

### Practice

- [[Brewing Methods]] — every common way of turning ground coffee and hot water into a drink, with
  recipes, ratios and the mistakes that each method forgives or punishes.
- [[Roasting Journal]] — a season of home roasting written up batch by batch, including the failures.
  Its batch table is the largest dataset in the handbook.
- [[Brewing Methods#Pour-over|Pour-over in detail]] — the single most discussed method gets its own
  section, linked here directly.

### Background

- [[Origins and Varieties]] — a long walk through the coffee belt, region by region, with notes on the
  plants themselves and the people who grow them.
- [[Extraction Science]] — the chemistry and physics of brewing, with formulas, diagrams and a little
  code for those who like to check the arithmetic.
- [[Glossary|The glossary]] — short definitions of every specialist word used elsewhere, from
  *acidity* to *yield*.

### Projects

- [[Cafe Opening Plan]] — a realistic project plan for opening a small specialty café, with checklists,
  a budget and a timeline.
- [[Third Wave Talk]] — a short slide deck about the "third wave" of coffee, written to be presented.

### Still to write

- [[Decaf Processes]] — how caffeine is removed from green coffee. This note does not exist yet; the
  link is here on purpose, as a reminder.

## A suggested reading path

1. Start with the [[Glossary#Bloom|bloom]] and [[Glossary#Extraction|extraction]] entries, so the
   vocabulary is familiar.
2. Read the [French press](brewing-methods.md#french-press) section and brew one cup that way. It is the
   most forgiving method.
3. Move on to [[Brewing Methods#Pour-over]] and compare the two cups side by side.
4. When the difference starts to make you curious, read [[Extraction Science]].
5. Finally, read [[Origins and Varieties]] with a cup from a single origin beside you.

## Conventions used throughout

Temperatures are given in degrees Celsius. Weights are in grams, and ratios are written as
*coffee : water*, so `1:16` means one gram of coffee for every sixteen grams of water. Times are written
as `mm:ss`. Where a recipe gives a range, start in the middle of it and adjust one variable at a time.

| Symbol | Meaning                          | Example        |
|--------|----------------------------------|----------------|
| `g`    | grams                            | 18 g           |
| `°C`   | degrees Celsius                  | 94 °C          |
| `TDS`  | total dissolved solids, in %     | 1.35 %         |
| `EY`   | extraction yield, in %           | 20.5 %         |
| `1:n`  | ratio of coffee to water by mass | 1:16           |

## Map of the notes

```mermaid
flowchart TD
    I[Index] --> B[Brewing Methods]
    I --> R[Roasting Journal]
    I --> O[Origins and Varieties]
    I --> E[Extraction Science]
    I --> C[Cafe Opening Plan]
    I --> T[Third Wave Talk]
    I --> G[Glossary]
    B --> E
    E --> G
    R --> O
    C --> B
    T --> O
```

See also the earlier, shorter sample folder: [Coffee and science](../coffee-and-science/01-welcome.md).
