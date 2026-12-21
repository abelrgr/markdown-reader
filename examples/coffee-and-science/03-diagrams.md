# Diagrams

## Roasting flow

```mermaid
flowchart LR
    A[Drying] --> B[Maillard] --> C[First crack] --> D[Development]
```

## Sequence

```mermaid
sequenceDiagram
    actor Reader
    participant App as Markdown Reader
    participant OS as System
    Reader->>App: Opens notes.md
    App->>OS: Reads the file
    OS-->>App: UTF-8 text
    App-->>Reader: Safe document
```

## Breakdown

```mermaid
pie showData
    title Reading time
    "Text" : 45
    "Code" : 30
    "Formulas" : 15
    "Diagrams" : 10
```

## Invalid diagram

An error in a diagram does not break the rest of the document:

```mermaid
this is not a valid diagram !!!
```

Text after the invalid diagram.
