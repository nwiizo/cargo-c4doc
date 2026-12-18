# How does analysis reach the Rust modules?

[All views](README.md) · [Diagram source](code.mmd) · [Evidence](evidence.md)

The analyze function loads Cargo metadata and creates RustWalker state to traverse module files and collect syntax observations.

- Kind: Code
- Scope: Rust structural analysis

```mermaid
---
title: "Code: Rust structural analysis — How does analysis reach the Rust modules?"
---
flowchart TB
    accTitle: Code: Rust structural analysis — How does analysis reach the Rust modules#63;
    subgraph b_analysis["Rust structural analysis [Component]"]
    n_analyze_fn["analyze #91;Code#93; / Public / Rust function — Loads Cargo metadata and collects target analysis"]:::observed
    n_rust_walker["RustWalker #91;Code#93; / Internal / Rust struct / methods — Traverses Rust modules and syntax with source locations"]:::observed
    end
    n_analyze_fn -->|"Creates target traversal state and invokes file"| n_rust_walker
    classDef observed fill:#e8f1fa,stroke:#28577c,color:#132f46
    c4doc_legend["Legend<br/>Frame: component<br/>Blue solid boxes: Observed<br/>Solid arrows: Observed<br/>Observed: cited source, not semantic proof"]
    style c4doc_legend fill:#fff,stroke:#666,color:#222
```

## Reading notes

For each selected production target, analyze passes its source file to RustWalker::file. Follow mod declarations from that file. Tests, examples, benchmarks and build scripts are skipped as starting points.

Run cargo c4doc explore target/observations.json --source PATH with the file's path relative to source\_root. If traversal stopped, check diagnostics for the first affected path. An unlinked file may be a test or build input. Check how it enters the build before concluding that it is unused.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| analyze / Public | Code | Rust function | Loads Cargo metadata and collects target analysis | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262) |
| RustWalker / Internal | Code | Rust struct / methods | Traverses Rust modules and syntax with source locations | Observed: [src/rust\_analysis.rs:280–287](../../src/rust_analysis.rs#L280-L287); [src/rust\_analysis.rs:302–376](../../src/rust_analysis.rs#L302-L376); [src/rust\_analysis.rs:452–536](../../src/rust_analysis.rs#L452-L536) |

## Relationships

| From → To | Interaction | Technology | Evidence |
| --- | --- | --- | --- |
| analyze → RustWalker | Creates target traversal state and invokes file | — | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262) |

## Your task

- **Investigate a missing Rust module** · Done when you can tell whether the expected target was selected and locate the module or the next diagnostic to investigate.

Next in the full guide: [Who selects the starting files for Rust analysis?](landscape.md).
