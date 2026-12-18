# From a Rust name to the architecture guide

Use `explore` to investigate a Rust implementation before you have a C4 model,
or to review how an existing guide describes it. Use `guide` to start with a reader's
task and `drift` to compare snapshots, including files that nobody has cited.

## Trace one operation

From the cargo-c4doc checkout with the matching binary on your path, choose an
unused filename for the analysis. The output writer refuses overwrites.

```sh
cargo c4doc analyze . --output target/observations.json
cargo c4doc explore target/observations.json --limit 5
cargo c4doc explore target/observations.json --source src/main.rs
cargo c4doc explore target/observations.json --symbol documents --model docs/c4.json
cargo c4doc guide --job verify_render
```

Open the `render::documents` call in [command dispatch](../src/main.rs).
Follow it to [the definition](../src/render.rs), which checks the model before
building any documents. The `?` in the caller explains why an error prevents
publication. Compare that condition to the [sequence](../examples/docs/render_flow.md).

Try `--symbol lookup` next. Two modules define that name. Add
`--source src/render/guide.rs` to focus on navigation. Inspect the full expressions
at the possible call sites to distinguish the guide from Rust exploration.

## Selecting observations

| Filter | Results |
| --- | --- |
| None | Cargo targets, reachable file modules and unlinked Rust paths |
| `--source PATH` | Module contexts, definitions and imports for one path relative to the analysis's `source_root` |
| `--symbol NAME` | Definitions with that exact name, possible call sites, related names and calls inside the matching definitions |
| Both | File-specific definitions, their calls and related names. Possible callers still span the snapshot |

Use an unqualified item name. Matching compares the last segment of the saved
call expression, including method calls and paths. Inspect imports, aliases,
receiver types, trait implementations, macros and conditional compilation in
the checkout. A unique spelling match can still refer to a dependency. Line
order alone cannot establish runtime order, success or frequency.

## Connecting to C4

`--model PATH` optionally adds `model_matches`. Each entry identifies a visible
element, relationship or component mapping by `kind` and `id`, with its description
or rationale, recorded citation, views and reader jobs. The same citation on a
repeated step appears once. Visibility follows the [guide rules](../skills/c4-rust-docs/references/model.md#reader-tasks),
including perspective filters and nested scenario branches.

| `matched_by` | What to inspect |
| --- | --- |
| `file` | A citation in a selected reachable file when no symbol was requested |
| `definition` | Overlap with the inclusive line range of a matching definition |
| `call_site` | A possible caller's expression starts within the cited range |
| `hash_mismatch` | Only the path matches. Review the file before trusting the recorded lines |

Definition overlap takes precedence over a call site. With different file
digests, the command lists visible citations for the affected path even if
the line numbers have moved. These matches suggest claims to inspect. Broad
citations may include unrelated behavior. Empty results cannot prove that a
change is safe. Run `check` against the current source before publishing.

## JSON and automation

`explore` reads a saved version 1 analysis (up to 32 MiB) and an optional model
(up to 8 MiB). It never executes Cargo, loads files from the recorded checkout
or refreshes hashes. The CLI reads the full inputs on each invocation.

- `--json` reports `schema_version: 1`, `source_root`, `complete`, `diagnostics`,
  `summary`, pagination fields, `results`, optional `model_matches` and `limitations`.
- `summary.files` counts distinct reachable paths. Definition and call totals
  retain each target context, including a module compiled in both bin and lib.
- `results.kind` selects `overview`, `source` or `symbol`. Each list has `total`
  and `entries`. `call_sites` and `calls` carry the enclosing definition's `source`
  and a separate expression start `line`. `related` groups called names with local
  definitions across the full selection. It gives a source only for one match.
- `--limit` accepts 1 through 100 and defaults to 20 entries per section.
  Pass `next_offset` to `--offset` with the same filters and limit until it is null.
  Shorter sections can be empty while another has more results.
- Complete queries exit 0. Incomplete snapshots emit results and diagnostics
  and exit 1, including when a selection is empty. An invalid input, an unknown
  or unlinked path in a complete analysis, or a name with neither a definition
  nor a possible call site returns 1 with an error on stderr. Invalid command
  usage returns 2.
