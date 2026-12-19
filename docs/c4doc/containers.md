# What do I need to run?

[All views](README.md) · [Diagram source](containers.mmd) · [Evidence](evidence.md)

One Rust executable checks and renders the model. The analyze command also runs Cargo to find the project's packages and targets.

- Kind: Container
- Scope: cargo-c4doc

```mermaid
---
title: "Container: cargo-c4doc — What do I need to run?"
---
flowchart TB
    accTitle: Container: cargo-c4doc — What do I need to run#63;
    n_author["Documentation author #91;Person#93; — Reviews source and describes the architecture with a coding agent"]:::observed
    n_cargo["Cargo #91;Software system#93; — Reports workspace packages and their targets"]:::observed
    subgraph b_tool["cargo-c4doc [Software system]"]
    n_cli["cargo-c4doc CLI #91;Container#93; / Rust / clap — Runs subcommands and emits JSON#44; documents#44; and diagnostics"]:::observed
    end
    n_author -->|"Supplies arguments and models#44; then reads results #91;Command line / JSON / Markdown#93;"| n_cli
    n_cli -->|"Requests target metadata during analysis #91;cargo metadata / JSON#93;"| n_cargo
    classDef observed fill:#e8f1fa,stroke:#28577c,color:#132f46
    c4doc_legend["Legend<br/>Frame: system<br/>Blue solid boxes: Observed<br/>Solid arrows: Observed<br/>Observed: cited source, not semantic proof"]
    style c4doc_legend fill:#fff,stroke:#666,color:#222
```

## Reading notes

Follow the arrow out of the frame to Cargo. The CLI starts a separate command for metadata. Its linked Rust parser runs inside the CLI. Look for the same distinction between processes, linked code and persistent stores in the project you are describing.

Run cargo c4doc analyze . and check complete and diagnostics. For a new guide, use cargo c4doc init --title followed by the project name. Edit docs/c4.json outside the generated directory. Cite inspected source for each observed claim. Mark assumptions as inferred and explain what would confirm them.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| Documentation author | Person | — | Reviews source and describes the architecture with a coding agent | Observed: [src/main.rs:16–27](../../src/main.rs#L16-L27) |
| cargo-c4doc CLI<br/>[Where does the model get checked?](components.md)<br/>[What happens when I render a model?](render_flow.md) | Container | Rust / clap | Runs subcommands and emits JSON, documents, and diagnostics | Observed: [src/main.rs:191–398](../../src/main.rs#L191-L398) |
| Cargo | Software system | — | Reports workspace packages and their targets | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |

## Relationships

| From → To | Interaction | Technology | Evidence |
| --- | --- | --- | --- |
| Documentation author → cargo-c4doc CLI | Supplies arguments and models, then reads results | Command line / JSON / Markdown | Observed: [src/main.rs:191–398](../../src/main.rs#L191-L398) |
| cargo-c4doc CLI → Cargo | Requests target metadata during analysis | cargo metadata / JSON | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |

## Your task

- **Prepare a first architecture guide** · Done when you can identify what runs independently and which claims still need a source or an explicit assumption.

Next in the full guide: [Where does the model get checked?](components.md).
