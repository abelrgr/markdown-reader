# Diagramas

## Flujo de tueste

```mermaid
flowchart LR
    A[Secado] --> B[Maillard] --> C[Primer crack] --> D[Desarrollo]
```

## Secuencia

```mermaid
sequenceDiagram
    actor Lector
    participant App as Markdown Reader
    participant SO as Sistema
    Lector->>App: Abre notas.md
    App->>SO: Lee el archivo
    SO-->>App: Texto UTF-8
    App-->>Lector: Documento seguro
```

## Reparto

```mermaid
pie showData
    title Tiempo de lectura
    "Texto" : 45
    "Código" : 30
    "Fórmulas" : 15
    "Diagramas" : 10
```

## Diagrama inválido

Un error en un diagrama no rompe el resto del documento:

```mermaid
esto no es un diagrama válido !!!
```

Texto después del diagrama inválido.
