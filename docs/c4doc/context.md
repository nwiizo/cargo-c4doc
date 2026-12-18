# How does code become an architecture guide?

[All views](README.md) · [Diagram source](context.mmd) · [Evidence](evidence.md)

The author uses cargo-c4doc to collect source observations, check a model, and generate documentation. The coding agent decides what those observations mean for the architecture.

- Kind: System context
- Scope: cargo-c4doc

```mermaid
---
title: "System context: cargo-c4doc — How does code become an architecture guide?"
---
flowchart TB
    accTitle: System context: cargo-c4doc — How does code become an architecture guide#63;
    n_author["Documentation author #91;Person#93; — Reviews source and describes the architecture with a coding agent"]:::observed
    n_tool["cargo-c4doc #91;Software system#93; — Supports Rust C4 documentation through analysis#44; change review#44; validation#44; and rendering"]:::observed
    n_author -->|"Requests analysis#44; change review#44; model validation#44; and documentation"| n_tool
    classDef observed fill:#e8f1fa,stroke:#28577c,color:#132f46
    c4doc_legend["Legend<br/>Blue solid boxes: Observed<br/>Solid arrows: Observed<br/>Observed: cited source, not semantic proof"]
    style c4doc_legend fill:#fff,stroke:#666,color:#222
```

## Reading notes

Start at the author and follow the request to the tool. The same CLI supports collecting evidence, checking a model, reviewing source changes, and publishing a guide.

This view focuses on the author's decisions. The Container view shows the external tool needed for Rust analysis.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| Documentation author | Person | — | Reviews source and describes the architecture with a coding agent | Observed: [src/main.rs:16–25](../../src/main.rs#L16-L25) |
| cargo-c4doc<br/>[What do I need to run?](containers.md)<br/>[How could a local CLI instance be shown?](deployment.md) | Software system | — | Supports Rust C4 documentation through analysis, change review, validation, and rendering | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |

## Relationships

| From → To | Interaction | Technology | Evidence |
| --- | --- | --- | --- |
| Documentation author → cargo-c4doc | Requests analysis, change review, model validation, and documentation | — | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |

## Your task

- **Prepare a first architecture guide** → [What do I need to run?](containers.md)

Next in the full guide: [What do I need to run?](containers.md).
