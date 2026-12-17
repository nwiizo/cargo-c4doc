# Evidence

[All views](README.md)

Source digests cover the complete file. After a source changes, inspect the affected claim before replacing the citation with `cargo c4doc cite`.

| Claim | Status and references |
| --- | --- |
| Element: Documentation author | Observed: [src/main.rs:16–25](../../src/main.rs#L16-L25) |
| Element: cargo-c4doc | Observed: [src/main.rs:27–133](../../src/main.rs#L27-L133) |
| Element: Cargo | Observed: [src/rust\_analysis.rs:128–152](../../src/rust_analysis.rs#L128-L152) |
| Element: cargo-c4doc CLI | Observed: [src/main.rs:154–339](../../src/main.rs#L154-L339) |
| Element: Command dispatch | Observed: [src/main.rs:154–321](../../src/main.rs#L154-L321) |
| Element: Rust structural analysis | Observed: [src/rust\_analysis.rs:118–260](../../src/rust_analysis.rs#L118-L260) |
| Element: Observation comparison | Observed: [src/drift.rs:353–437](../../src/drift.rs#L353-L437) |
| Element: C4 model validation | Observed: [src/check.rs:58–327](../../src/check.rs#L58-L327) |
| Element: Document rendering | Observed: [src/render.rs:10–313](../../src/render.rs#L10-L313); [src/render/guide.rs:33–123](../../src/render/guide.rs#L33-L123) |
| Element: Output publication | Observed: [src/output.rs:19–46](../../src/output.rs#L19-L46); [src/output.rs:88–162](../../src/output.rs#L88-L162) |
| Element: analyze | Observed: [src/rust\_analysis.rs:118–260](../../src/rust_analysis.rs#L118-L260) |
| Element: RustWalker | Observed: [src/rust\_analysis.rs:278–285](../../src/rust_analysis.rs#L278-L285); [src/rust\_analysis.rs:300–369](../../src/rust_analysis.rs#L300-L369) |
| Element: Developer workstation | **Inferred**: Illustrates local CLI execution; no specific host or production environment was investigated. |
| Element: CLI process | **Inferred**: Represents one CLI invocation to demonstrate deployment notation. |
| Relationship: Requests analysis, change review, model validation, and documentation | Observed: [src/main.rs:27–133](../../src/main.rs#L27-L133) |
| Relationship: Requests the project's packages and targets | Observed: [src/rust\_analysis.rs:128–152](../../src/rust_analysis.rs#L128-L152) |
| Relationship: Requests target metadata during analysis | Observed: [src/rust\_analysis.rs:128–152](../../src/rust_analysis.rs#L128-L152) |
| Relationship: Supplies arguments and models, then reads results | Observed: [src/main.rs:154–339](../../src/main.rs#L154-L339) |
| Relationship: Requests the selected Rust project's structure | Observed: [src/main.rs:156–164](../../src/main.rs#L156-L164) |
| Relationship: Compares saved observations and optionally applies the review gate | Observed: [src/main.rs:186–203](../../src/main.rs#L186-L203) |
| Relationship: Requests model diagnostics | Observed: [src/main.rs:225–267](../../src/main.rs#L225-L267) |
| Relationship: Builds documents from a validated model | Observed: [src/main.rs:268–318](../../src/main.rs#L268-L318) |
| Relationship: Validates the model and citations before rendering | Observed: [src/render.rs:10–23](../../src/render.rs#L10-L23) |
| Relationship: Saves documents or compares them with existing output | Observed: [src/main.rs:309–317](../../src/main.rs#L309-L317) |
| Relationship: Creates target traversal state and invokes file | Observed: [src/rust\_analysis.rs:118–260](../../src/rust_analysis.rs#L118-L260) |

<a id="implementation-validation"></a>

## Implementation of C4 model validation

Source checks used for observed claims and component implementation mappings.

| Source | Contribution |
| --- | --- |
| [src/check.rs:483–529](../../src/check.rs#L483-L529) | Checks each cited range and digest against the inspected file. |
| [src/source.rs:56–81](../../src/source.rs#L56-L81) | Opens the repository-relative source and counts the lines used for range checks. |
