# Where does the model get checked?

[All views](README.md) · [Diagram source](components.mmd) · [Evidence](evidence.md)

Document rendering calls model validation before producing a guide. Command dispatch then hands the prepared documents to publication, which checks for manual edits before saving.

- Kind: Component
- Scope: cargo-c4doc CLI

```mermaid
---
title: "Component: cargo-c4doc CLI — Where does the model get checked? — stage"
---
flowchart TB
    accTitle: Component: cargo-c4doc CLI — Where does the model get checked#63; — stage
    subgraph b_tool["cargo-c4doc [Software system]"]
    subgraph b_cli["cargo-c4doc CLI [Container]"]
    n_dispatch["Command dispatch #91;Component#93; / Rust / main.rs — Parses arguments#44; invokes operations#44; and returns results / stage: Command routing"]:::observed
    n_analysis["Rust structural analysis #91;Component#93; / Rust / tree-sitter-rust / Cargo metadata — Collects Rust syntax and locates definitions and calls in saved observations / stage: Observation"]:::observed
    n_comparison["Observation comparison #91;Component#93; / Rust / drift.rs / persisted JSON — Finds changed targets#44; metadata#44; and source files requiring architecture review / stage: Observation"]:::observed
    n_validation["C4 model validation #91;Component#93; / Rust / check.rs — Checks hierarchy#44; views#44; relationships#44; and citations / stage: Model review"]:::observed
    n_rendering["Document rendering #91;Component#93; / Rust / render.rs — Builds reading paths#44; diagrams and evidence tables / stage: Document generation"]:::observed
    n_publishing["Output publication #91;Component#93; / Rust / filesystem / SHA-256 — Checks for manual edits and saves prepared documents / stage: Document generation"]:::observed
    end
    end
    n_dispatch -->|"Collects or explores Rust observations"| n_analysis
    n_dispatch -->|"Compares saved observations and optionally applies the review gate"| n_comparison
    n_dispatch -->|"Requests model diagnostics"| n_validation
    n_dispatch -->|"Builds documents from a validated model"| n_rendering
    n_rendering -->|"Validates the model and citations before rendering"| n_validation
    n_dispatch -->|"Saves documents or compares them with existing output"| n_publishing
    classDef observed fill:#e8f1fa,stroke:#28577c,color:#132f46
    c4doc_note_0["Note: Auxiliary inventory and citation commands are omitted."]
    c4doc_legend["Legend<br/>Frames: system and container<br/>Blue solid boxes: Observed<br/>Solid arrows: Observed<br/>Observed: cited source, not semantic proof"]
    style c4doc_legend fill:#fff,stroke:#666,color:#222
```

## Perspective: stage

- **Command routing** — Command dispatch

- **Document generation** — Document rendering, Output publication

- **Model review** — C4 model validation

- **Observation** — Rust structural analysis, Observation comparison

## Reading notes

Follow Command dispatch to Document rendering, then to C4 model validation. Output publication is a separate responsibility: producing a valid guide and replacing an existing directory involve different checks.

Before updating a citation, run cargo c4doc guide --source src/render.rs to find pages that cite the file. The lookup reads the recorded model. Use cargo c4doc check to verify it against the current checkout.

To verify the validation arrow in this checkout, run cargo c4doc analyze . --output target/observations.json with an unused output path, then cargo c4doc explore target/observations.json --symbol documents --model docs/c4.json. Find the render\_checks relationship and inspect the early return after check::validate in src/render.rs.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| Command dispatch | Component | Rust / main.rs | Parses arguments, invokes operations, and returns results | Observed: [src/main.rs:189–378](../../src/main.rs#L189-L378) |
| Rust structural analysis<br/>[Implementation](evidence.md#implementation-analysis)<br/>[How does analysis reach the Rust modules?](code.md) | Component | Rust / tree-sitter-rust / Cargo metadata | Collects Rust syntax and locates definitions and calls in saved observations | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262); [src/rust\_analysis/explore.rs:204–328](../../src/rust_analysis/explore.rs#L204-L328) |
| Observation comparison | Component | Rust / drift.rs / persisted JSON | Finds changed targets, metadata, and source files requiring architecture review | Observed: [src/drift.rs:349–498](../../src/drift.rs#L349-L498) |
| C4 model validation<br/>[Implementation](evidence.md#implementation-validation) | Component | Rust / check.rs | Checks hierarchy, views, relationships, and citations | Observed: [src/check.rs:58–327](../../src/check.rs#L58-L327) |
| Document rendering | Component | Rust / render.rs | Builds reading paths, diagrams and evidence tables | Observed: [src/render.rs:10–313](../../src/render.rs#L10-L313); [src/render/guide.rs:44–167](../../src/render/guide.rs#L44-L167) |
| Output publication | Component | Rust / filesystem / SHA-256 | Checks for manual edits and saves prepared documents | Observed: [src/output.rs:19–46](../../src/output.rs#L19-L46); [src/output.rs:88–162](../../src/output.rs#L88-L162) |

## Relationships

| From → To | Interaction | Technology | Evidence |
| --- | --- | --- | --- |
| Command dispatch → Rust structural analysis | Collects or explores Rust observations | — | Observed: [src/main.rs:191–222](../../src/main.rs#L191-L222) |
| Command dispatch → Observation comparison | Compares saved observations and optionally applies the review gate | — | Observed: [src/main.rs:244–264](../../src/main.rs#L244-L264) |
| Command dispatch → C4 model validation | Requests model diagnostics | — | Observed: [src/main.rs:282–324](../../src/main.rs#L282-L324) |
| Command dispatch → Document rendering | Builds documents from a validated model | — | Observed: [src/main.rs:325–375](../../src/main.rs#L325-L375) |
| Document rendering → C4 model validation | Validates the model and citations before rendering | — | Observed: [src/render.rs:10–23](../../src/render.rs#L10-L23) |
| Command dispatch → Output publication | Saves documents or compares them with existing output | — | Observed: [src/main.rs:366–374](../../src/main.rs#L366-L374) |

## Your task

- **Update a guide without losing edits** · Done when you have reviewed the affected claims, preserved manual edits and verified the regenerated guide with render --check.

- **Verify an interaction against the Rust source** → [What happens when I render a model?](render_flow.md)

Next in the full guide: [What happens when I render a model?](render_flow.md).
