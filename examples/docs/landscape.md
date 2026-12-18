# Who selects the starting files for Rust analysis?

[All views](README.md) · [Diagram source](landscape.mmd) · [Evidence](evidence.md)

Cargo reports the available targets. cargo-c4doc selects the packages and production targets to explore before it follows any Rust module declarations.

- Kind: System landscape
- Scope: Cross-system

```mermaid
---
title: "System landscape: Cross-system — Who selects the starting files for Rust analysis?"
---
flowchart TB
    accTitle: System landscape: Cross-system — Who selects the starting files for Rust analysis#63;
    n_author["Documentation author #91;Person#93; — Reviews source and describes the architecture with a coding agent"]:::observed
    n_tool["cargo-c4doc #91;Software system#93; — Supports Rust C4 documentation through analysis#44; change review#44; validation#44; and rendering"]:::observed
    n_cargo["Cargo #91;Software system#93; — Reports workspace packages and their targets"]:::observed
    n_author -->|"Requests analysis#44; change review#44; model validation#44; and documentation"| n_tool
    n_tool -->|"Requests the project#39;s packages and targets"| n_cargo
    classDef observed fill:#e8f1fa,stroke:#28577c,color:#132f46
    c4doc_legend["Legend<br/>Blue solid boxes: Observed<br/>Solid arrows: Observed<br/>Observed: cited source, not semantic proof"]
    style c4doc_legend fill:#fff,stroke:#666,color:#222
```

## Reading notes

Save an analysis with cargo c4doc analyze . --output target/observations.json using an unused filename. Run cargo c4doc explore target/observations.json and check the Cargo targets. A package manifest selects that package by default. A virtual workspace manifest selects the workspace members.

If the package is missing, check the manifest and any --package selection. If cargo metadata failed, read that error first. Once you find the target, follow its source into the module walker in the Code view.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| Documentation author | Person | — | Reviews source and describes the architecture with a coding agent | Observed: [src/main.rs:16–25](../../src/main.rs#L16-L25) |
| cargo-c4doc<br/>[How does code become an architecture guide?](context.md)<br/>[What do I need to run?](containers.md)<br/>[How could a local CLI instance be shown?](deployment.md) | Software system | — | Supports Rust C4 documentation through analysis, change review, validation, and rendering | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |
| Cargo | Software system | — | Reports workspace packages and their targets | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |

## Relationships

| From → To | Interaction | Technology | Evidence |
| --- | --- | --- | --- |
| Documentation author → cargo-c4doc | Requests analysis, change review, model validation, and documentation | — | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |
| cargo-c4doc → Cargo | Requests the project's packages and targets | — | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |

## Your task

- **Investigate a missing Rust module** → [How does analysis reach the Rust modules?](code.md)

Next in the full guide: [How could a local CLI instance be shown?](deployment.md).
