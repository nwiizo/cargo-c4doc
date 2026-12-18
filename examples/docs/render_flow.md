# What happens when I render a model?

[All views](README.md) · [Diagram source](render_flow.mmd) · [Evidence](evidence.md)

After validation, Command dispatch asks Output publication to check the existing guide or save the prepared documents.

- Kind: Dynamic
- Scope: cargo-c4doc CLI

```mermaid
---
title: "Dynamic: cargo-c4doc CLI — What happens when I render a model?"
---
sequenceDiagram
    accTitle: Dynamic: cargo-c4doc CLI — What happens when I render a model#63;
    autonumber
    participant n_dispatch as Command dispatch [Component / Observed]
    participant n_rendering as Document rendering [Component / Observed]
    participant n_validation as C4 model validation [Component / Observed]
    participant n_publishing as Output publication [Component / Observed]
    Note over n_dispatch,n_publishing: Legend<br/>Solid arrows: interactions<br/>Dashed arrows: responses<br/>Relationship evidence: Observed<br/>Observed: cited source, not semantic proof<br/>Relationship evidence does not prove execution order
    n_dispatch->>n_rendering: Submit the model
    n_rendering->>n_validation: Check C4 consistency and citations
    n_rendering-->>n_dispatch: Return prepared documents
    alt Check mode
    n_dispatch->>n_publishing: Compare the generated files with the existing guide
    else Write mode
    n_dispatch->>n_publishing: Check for manual edits and save the documents
    end
```

## Reading notes

Follow the model from Command dispatch to Document rendering. The return arrow carries documents prepared in memory; saving happens afterward through Output publication.

Open the call site for render::documents in src/main.rs. The ? operator returns an error to the caller before output::publish can run. The sequence shows the path where rendering succeeds.

Both branches assume validation succeeds. If a citation is stale, read the changed source, revise the claim and use cargo c4doc cite to refresh its range and hash. If publication finds manual edits, render to a fresh directory, compare the two copies and preserve those edits outside the generated directory before replacing it.

In this checkout, run cargo c4doc render --output examples/docs and repeat with --check. For a project using the standard docs/c4doc directory, use cargo c4doc render and cargo c4doc render --check.

## Elements

| Name | Kind | Technology | Responsibility | Evidence |
| --- | --- | --- | --- | --- |
| Command dispatch | Component | Rust / main.rs | Parses arguments, invokes operations, and returns results | Observed: [src/main.rs:189–378](../../src/main.rs#L189-L378) |
| Document rendering | Component | Rust / render.rs | Builds reading paths, diagrams and evidence tables | Observed: [src/render.rs:10–313](../../src/render.rs#L10-L313); [src/render/guide.rs:44–167](../../src/render/guide.rs#L44-L167) |
| C4 model validation<br/>[Implementation](evidence.md#implementation-validation) | Component | Rust / check.rs | Checks hierarchy, views, relationships, and citations | Observed: [src/check.rs:58–327](../../src/check.rs#L58-L327) |
| Output publication | Component | Rust / filesystem / SHA-256 | Checks for manual edits and saves prepared documents | Observed: [src/output.rs:19–46](../../src/output.rs#L19-L46); [src/output.rs:88–162](../../src/output.rs#L88-L162) |

## Scenario

Step order and scenario wording are authored by the agent and require review. Evidence below supports the referenced static interaction; it does not prove execution order.

| Step | From → To | Interaction | Relationship evidence |
| --- | --- | --- | --- |
| 1 | Command dispatch → Document rendering | Submit the model | Observed: [src/main.rs:325–375](../../src/main.rs#L325-L375) |
| 2 | Document rendering → C4 model validation | Check C4 consistency and citations | Observed: [src/render.rs:10–23](../../src/render.rs#L10-L23) |
| 3 | Document rendering → Command dispatch | Return prepared documents | Observed: [src/main.rs:325–375](../../src/main.rs#L325-L375) |
| | | **If** Check mode | |
| 4 | Command dispatch → Output publication | Compare the generated files with the existing guide | Observed: [src/main.rs:366–374](../../src/main.rs#L366-L374) |
| | | **Else** Write mode | |
| 5 | Command dispatch → Output publication | Check for manual edits and save the documents | Observed: [src/main.rs:366–374](../../src/main.rs#L366-L374) |
| | | **End block** | |

## Your task

- **Update a guide without losing edits** → [Where does the model get checked?](components.md)

- **Verify an interaction against the Rust source** · Done when you can point to the validation call and explain why a validation error prevents publication.

Next in the full guide: [How does analysis reach the Rust modules?](code.md).
