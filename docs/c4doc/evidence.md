# Evidence

[All views](README.md)

Source digests cover the complete file. After a source changes, inspect the affected claim before replacing the citation with `cargo c4doc cite`.

| Claim | Status and references |
| --- | --- |
| Element: Documentation author | Observed: [src/main.rs:16–25](../../src/main.rs#L16-L25) |
| Element: cargo-c4doc | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |
| Element: Cargo | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |
| Element: cargo-c4doc CLI | Observed: [src/main.rs:189–396](../../src/main.rs#L189-L396) |
| Element: Command dispatch | Observed: [src/main.rs:189–378](../../src/main.rs#L189-L378) |
| Element: Rust structural analysis | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262); [src/rust\_analysis/explore.rs:204–328](../../src/rust_analysis/explore.rs#L204-L328) |
| Element: Observation comparison | Observed: [src/drift.rs:349–498](../../src/drift.rs#L349-L498) |
| Element: C4 model validation | Observed: [src/check.rs:58–327](../../src/check.rs#L58-L327) |
| Element: Document rendering | Observed: [src/render.rs:10–313](../../src/render.rs#L10-L313); [src/render/guide.rs:44–167](../../src/render/guide.rs#L44-L167) |
| Element: Output publication | Observed: [src/output.rs:19–46](../../src/output.rs#L19-L46); [src/output.rs:88–162](../../src/output.rs#L88-L162) |
| Element: analyze | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262) |
| Element: RustWalker | Observed: [src/rust\_analysis.rs:280–287](../../src/rust_analysis.rs#L280-L287); [src/rust\_analysis.rs:302–376](../../src/rust_analysis.rs#L302-L376); [src/rust\_analysis.rs:452–536](../../src/rust_analysis.rs#L452-L536) |
| Element: Developer workstation | **Inferred**: Illustrates local CLI execution; no specific host or production environment was investigated. |
| Element: CLI process | **Inferred**: Represents one CLI invocation to demonstrate deployment notation. |
| Relationship: Requests analysis, change review, model validation, and documentation | Observed: [src/main.rs:27–160](../../src/main.rs#L27-L160) |
| Relationship: Requests the project's packages and targets | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |
| Relationship: Requests target metadata during analysis | Observed: [src/rust\_analysis.rs:130–154](../../src/rust_analysis.rs#L130-L154) |
| Relationship: Supplies arguments and models, then reads results | Observed: [src/main.rs:189–396](../../src/main.rs#L189-L396) |
| Relationship: Collects or explores Rust observations | Observed: [src/main.rs:191–222](../../src/main.rs#L191-L222) |
| Relationship: Compares saved observations and optionally applies the review gate | Observed: [src/main.rs:244–264](../../src/main.rs#L244-L264) |
| Relationship: Requests model diagnostics | Observed: [src/main.rs:282–324](../../src/main.rs#L282-L324) |
| Relationship: Builds documents from a validated model | Observed: [src/main.rs:325–375](../../src/main.rs#L325-L375) |
| Relationship: Validates the model and citations before rendering | Observed: [src/render.rs:10–23](../../src/render.rs#L10-L23) |
| Relationship: Saves documents or compares them with existing output | Observed: [src/main.rs:366–374](../../src/main.rs#L366-L374) |
| Relationship: Creates target traversal state and invokes file | Observed: [src/rust\_analysis.rs:120–262](../../src/rust_analysis.rs#L120-L262) |

<a id="implementation-analysis"></a>

## Implementation of Rust structural analysis

How explore finds names to investigate and connects source locations to the guide.

| Source | Contribution |
| --- | --- |
| [src/rust\_analysis/explore.rs:126–168](../../src/rust_analysis/explore.rs#L126-L168) | Groups calls by their final name before pagination. Even a single matching definition needs a receiver or import check. |
| [src/rust\_analysis/explore/evidence.rs:35–139](../../src/rust_analysis/explore/evidence.rs#L35-L139) | Compares file digests before matching visible citations to Rust ranges, then lists the pages and reader tasks that use those claims. |

<a id="implementation-validation"></a>

## Implementation of C4 model validation

Source checks used for observed claims and component implementation mappings.

| Source | Contribution |
| --- | --- |
| [src/check.rs:483–529](../../src/check.rs#L483-L529) | Checks each cited range and digest against the inspected file. |
| [src/source.rs:56–81](../../src/source.rs#L56-L81) | Opens the repository-relative source and counts the lines used for range checks. |
