# cargo-c4doc

A Rust CLI and coding-agent skill that turn a Rust project into an architecture guide you can follow back to the code.

Start with what someone wants to do. Follow the request across applications, find the responsibilities behind it, and open the supporting source. The generated guide connects short explanations, C4 diagrams, and checked citations.

The CLI collects Cargo targets and Rust syntax. A coding agent inspects the code, identifies responsibilities and runtime boundaries, and writes a JSON model. The CLI validates that model and its citations, then generates Markdown and Mermaid.

Read the [tool's own architecture guide](docs/c4doc/README.md) to see the output, or follow
[a model through validation and publication](docs/c4doc/render_flow.md) for one concrete workflow.

## Find the page that helps with your change

From this checkout, use the local build to try the tasks in the bundled guide.

```sh
cargo run --locked -- guide
cargo run --locked -- guide --job update_guide
cargo run --locked -- guide --source src/render.rs
```

If the source has changed, start with the last command. It finds pages citing the file and
reports the recorded line ranges even when the current file no longer matches. Follow
`update_guide` to review those claims and preserve manual edits. Use `check` to verify the
new citations, then `render --check` to verify the generated files. For a new or uncited
file, compare [saved observations](docs/drift.md).

With the matching CLI installed, use `cargo c4doc guide` in your project. It reads
`docs/c4.json` by default. Pass an existing model explicitly, for example
`cargo c4doc guide c4.json`. Combine `--job ID` and `--source PATH` to narrow the search.
`--json` includes the selected pages, reading notes and recorded citations.

## Trace a workflow before drawing it

Where does rendering stop if a model is invalid? Run these commands from this
checkout. Version 0.1.2 adds `explore` and accepts existing version 1 analyses.

```sh
cargo run --locked -- analyze . --output target/observations.json
cargo run --locked -- explore target/observations.json
cargo run --locked -- explore target/observations.json --source src/main.rs
cargo run --locked -- explore target/observations.json --symbol documents --model docs/c4.json
cargo run --locked -- guide --job verify_render
```

The symbol search connects the `render_checks` relationship to
`check::validate` inside `documents` and locates the
`render::documents` call in `src/main.rs`. Read both sites. A failed check returns an
error, and the caller propagates it before reaching `output::publish`. That explains
why the [render sequence](docs/c4doc/render_flow.md) assumes successful validation.

`explore` works from one saved analysis, even without a model or checkout. Use
`--json` for recorded citations, `--limit` and `--offset` to page through results, and
`--source` with `--symbol` to narrow definitions. Name matches are leads to investigate.
See the [explore reference](docs/explore.md) for the output format and supported filters.

### Output from v0.1.2

This query selects the validation relationship from the CLI's own analysis.
The two page IDs tell you where to read about the check. The two job IDs tell
you which workflows rely on it.

```sh
cargo c4doc explore target/observations.json --symbol documents --model docs/c4.json --json |
  jq '.model_matches.entries[] | select(.id == "render_checks") | {id, matched_by, source, views, jobs}'
```

```json
{
  "id": "render_checks",
  "matched_by": "definition",
  "source": {
    "path": "src/render.rs",
    "start_line": 10,
    "end_line": 23,
    "sha256": "0392ceaf83e664d2123484d4e72be5fd36920ed90cee352de863134bb80879bf"
  },
  "views": [
    "components",
    "render_flow"
  ],
  "jobs": [
    "update_guide",
    "verify_render"
  ]
}
```

Running `cargo c4doc render` produces this
[sequence diagram](docs/c4doc/render_flow.mmd) from the same model.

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

## Installation

Requires **Rust 1.100 or newer**, Cargo, and a C compiler/linker for the tree-sitter
dependencies. On macOS, install the Xcode Command Line Tools; on Linux, install your
distribution's C build tools; on Windows, use the Rust MSVC toolchain with Visual
Studio C++ Build Tools. Cargo must remain available when analyzing Rust projects.

From a checkout or extracted source archive, install the CLI onto Cargo's binary path:

```sh
cargo install --path . --locked
cargo c4doc --help
```

Ensure Cargo's binary directory is on `PATH` (normally `~/.cargo/bin`, or
`%USERPROFILE%\.cargo\bin` on Windows). `cargo c4doc` and `cargo-c4doc` invoke the same CLI.

To install from the GitHub source:

```sh
git clone https://github.com/nwiizo/cargo-c4doc.git
cd cargo-c4doc
cargo install --path . --locked
```

Install the CLI from crates.io with Rust 1.100 or newer.

```sh
cargo install cargo-c4doc --version 0.1.2 --locked
```

Use 0.1.1 or later for `guide` and models containing `jobs`. Existing models without
`jobs` still work. Rust callers constructing `Model` directly can set `jobs: Vec::new()`.

### Install the agent skill

Copy the entire [`skills/c4-rust-docs`](skills/c4-rust-docs/SKILL.md) directory into
your agent's skills directory as `c4-rust-docs`, including `references/` and `agents/`.
Alternatively, link that directory using an absolute path and keep the checkout in place.
Reload your agent's skills, then invoke `$c4-rust-docs`. Installing the CLI with Cargo
does not install the skill; obtain it from the matching source release. A copied skill
uses the CLI on `PATH` and does not require the author's directory layout.

## Getting started

Try the bundled model from the source root before documenting another project:

```sh
cargo c4doc check --json
cargo c4doc render --check
```

Then ask your coding agent:

```text
Use $c4-rust-docs to document /path/to/rust-project.
Explain what the project lets a user do, then trace its main workflow.
Give each view a clear question, a short answer, and a useful detail to notice in the diagram.
Describe when a reader needs the guide and how they can tell they have the answer.
Pick the fewest views that support each task and link them in that order.
```

Documentation defaults to English in `docs/c4doc`. Explicitly requested Japanese documentation goes to `docs/c4doc-ja`, including Japanese-only requests, while preserving existing English output. An explicit destination overrides these skill defaults. The skill preserves IDs, commands, citations, and evidence classifications while translating explanatory text. Built-in renderer headings, legends, and diagnostics remain English; there is no `--language` flag. See [language guidance](skills/c4-rust-docs/references/languages.md).

When `cargo-c4doc` is on PATH, invoke it as `cargo c4doc`. Otherwise use the built binary's absolute path. In RTK-managed environments, prefix commands with `rtk proxy`.

```sh
# Run in the target Rust project
cargo c4doc analyze . --output rust-analysis.json
cargo c4doc scan . --output source-inventory.json
cargo c4doc init --title "Order service"
cargo c4doc schema > c4.schema.json

# The agent reads source code and edits docs/c4.json
cargo c4doc cite src/main.rs --start 1 --end 20

# Validate and generate
cargo c4doc check --json
cargo c4doc render

# Check source citations and generated content for drift
cargo c4doc render --check
```

`init` creates a draft at `docs/c4.json`. Keep the model beside the managed guide so
regenerating the guide cannot replace its input. Use `init --output PATH` to choose
another location. If you already have a model, reuse its path or move it once and
update your commands and CI.

| Command | Model | Generated directory |
| --- | --- | --- |
| `cargo c4doc render` | `docs/c4.json` | `docs/c4doc` |
| `cargo c4doc render --root project` | `project/docs/c4.json` | `project/docs/c4doc` |
| `cargo c4doc render --output examples/docs` | `docs/c4.json` | `examples/docs` |
| `cargo c4doc render MODEL` | The supplied file | `docs/c4` for compatibility with existing commands |

`check` and `render` look under `--root` for the default model. Explicit model and
`--output` paths are relative to your working directory unless absolute. Use the same
arguments when adding `--check` to a render command. This checkout uses the defaults.
In the v0.1.2 source archive the bundled guide lives in `examples/docs`, so use
`cargo c4doc render --output examples/docs --check` there.

Copy inspected `items[].source` observations into `evidence.sources` when they support a claim. Verify interactions by reading callers, imports, and implementations. Commands that create JSON output refuse to overwrite existing files.

For a Japanese model authored as `docs/c4.ja.json`, generate the separate edition with:

```sh
cargo c4doc render docs/c4.ja.json --root . --output docs/c4doc-ja
cargo c4doc render docs/c4.ja.json --root . --output docs/c4doc-ja --check
```

## Rust analysis

`analyze PATH` uses `cargo metadata --format-version 1 --no-deps --offline --locked` and tree-sitter-rust. It does not build the target or execute build.rs, tests, or procedural macros. Cargo follows the target project's toolchain configuration.

- Packages, production targets, and declared dependencies, including aliases, optional flags, features, and platform conditions.
- Ordinary modules, inline modules, raw identifiers such as `mod r#type;`, and supported `#[path]` declarations reachable from bin/lib roots.
- Functions, methods, structs, enums, traits, aliases, written visibility, signatures, attributes, and citations.
- Imports, extern crates, and syntactic call expressions. Long method chains omit arguments.
- Unlinked Rust files and diagnostics for parse errors, unexpanded item macros, and other unsupported constructs.

A package manifest selects that package; a virtual workspace root selects its packages. Use `--package NAME` to select one. **Use the returned `source_root` for `check` and `render --root`**, including when analyzing one workspace member.

`complete` means traversal of supported syntax succeeded, not that type resolution or architectural understanding is complete. Incomplete analysis emits JSON and exits with status 1. Test modules and test attributes are skipped; other cfg conditions are retained without evaluation. Macro expansion, dynamic dispatch, function pointers, and conditional module paths require further investigation. Reads are limited to 2 MiB per file and traversal to 32 module levels. Unlinked files may be tests, examples, or generation inputs.

`scan` is an auxiliary inventory. It respects ignore files and excludes hidden files, symlinks, and directories such as target, node_modules, and vendor. Defaults are 5,000 files and 2 MiB per file. It emits line counts and SHA-256 hashes, not contents. Review `truncated`, `skipped`, and `limitations`. Paths that cannot be cited, including Unix filenames with a literal backslash, appear in `skipped`. It is not a secret scanner.

Rust analysis does not cover browser-side code or CDN connections. Follow static asset embedding and HTTP routes into HTML, JavaScript, and configuration when modeling a web-enabled Rust application.

## Observation drift

Use `drift` to find changes that may require architecture review, including files that
the model does not cite:

```sh
cargo c4doc drift before-analysis.json after-analysis.json --model docs/c4.json --check
cargo c4doc drift before-analysis.json after-analysis.json --review
```

Use `--review` to group changed paths by the pages and reader tasks to revisit.
It reads `docs/c4.json` by default and keeps uncited paths in the report.
Both commands compare saved `analyze` results for the same root/package selection. Paired
`--before-scan` and `--after-scan` inputs add browser, configuration, deployment, and
other file changes. JSON output distinguishes production changes, informational unlinked
Rust files, and citation references. `--check` returns 1 for review candidates; incomplete
comparisons always return 1. See [the capture workflow, report format, and limitations](docs/drift.md).

## Models and views

`schema` generates JSON Schema from Rust types. Models use `schema_version: 1`; unknown fields, enum values, and versions are rejected. See the [model format](skills/c4-rust-docs/references/model.md) and [self-documentation model](docs/c4.json).

The optional [`jobs` array](skills/c4-rust-docs/references/model.md#reader-tasks) gives each
task a starting situation, a goal, an ordered list of existing views and a way to check the
result. The index and each relevant page show the next step or the completion criterion.
For example, a maintainer can start with the sequence of checks while a newcomer starts
with the system context. Both use the same architecture model.

The model's `views` array sets the general reading order. The index presents a short answer for each
view, and each page links to the next. In a view's Elements table, follow the links under
a name to explore other views scoped to that element. Use a reader's question for `title`, its answer for
`description`, and optional `notes` paragraphs for diagram guidance, source entry points,
conditions, and omissions. Supporting notes stay on the view page, keeping the index short.
Existing models without notes still work; older binaries must be upgraded to read the new
field. See [reader experience guidance](skills/c4-rust-docs/references/reader-experience.md).

| View | Scope | Output |
| --- | --- | --- |
| Context | One system, users, and external systems | Mermaid flowchart |
| Container | Applications/data stores within one system | Mermaid flowchart |
| Component | Responsibilities within one Container | Mermaid flowchart |
| Code | Types/functions within one Component | Mermaid flowchart |
| Landscape | Systems and users across a selected landscape | Mermaid flowchart |
| Dynamic | Ordered interactions referencing static relationships | Mermaid sequenceDiagram |
| Deployment | Nodes and instances in one environment | Mermaid flowchart |

Use a component's `code_mapping` to record which source ranges implement its responsibility
and why. The Elements table links to these mappings. If a mapped file changes,
`drift --model` names the components to review. Static logical views can group and filter
elements by owner, security classification, or another named perspective. Dynamic views can
show optional steps, retry loops, alternatives, and parallel branches. A Deployment view
can omit its focal system to show several systems on shared infrastructure. See the
[model fields and examples](skills/c4-rust-docs/references/model.md).

C4 abstractions use ordinary Mermaid shapes. Code views also use flowcharts. Each Markdown view contains a title, purpose, scope, legend, explanations, and citations. Standalone `.mmd` output includes a visible title with view type, scope, and deployment environment when applicable, an accessibility title, and a legend. Dynamic legends distinguish response arrows from evidence classifications and explain that relationship evidence does not establish execution order. Use a Mermaid renderer supporting YAML frontmatter (Mermaid 10.5+) for images; retain the Markdown for scenario conditions, omissions, and citations.

Legends explain only the styles in the displayed view. A sequence with the same relationship
evidence throughout shows that classification once. Mixed sequences label every message.
The Markdown tables retain the citations for each step.

Output includes `README.md`, `evidence.md`, each view's `.md`/`.mmd`, and a management manifest. Regeneration removes obsolete managed views. **Updates refuse unmanaged directories, manually edited generated files, and added handwritten files.** Keep handwritten documents outside the output directory. Files are prepared before directory replacement, with rollback for ordinary write failures. Concurrent writers and power-loss transactions are outside the supported scope.

### Preview a guide on macOS

`render` refuses symlinks anywhere in the output path, including parent directories.
On macOS, `/tmp` commonly points to `private/tmp`. Even a new directory under `/tmp`
can trigger this check. Inspect the destination before writing.

```sh
preview=$(mktemp -d /tmp/c4doc.XXXXXXXX) &&
  physical=$(cd "$preview" && pwd -P) &&
  printf '%s\n' "$preview" "$physical"
readlink /tmp
```

Confirm that the physical path is the temporary directory you just created. If it is,
use a new child directory for the generated files. The CLI never follows the link for you.

```sh
cargo c4doc render docs/c4.json --root . --output "${physical:?}/guide"
cargo c4doc render docs/c4.json --root . --output "${physical:?}/guide" --check
```

## Evidence and validation

`observed` requires a relative source path, one-based inclusive line range, and SHA-256 of the entire file. `inferred` requires a reason. Assumptions and unresolved questions remain visible; `--strict` treats warnings as failures.

Bare relationship labels such as “uses” or “depends on” produce a warning naming both
endpoints. Describe the request, event, or data exchanged. `--strict` also applies to
these warnings in existing models.

`check` validates IDs, hierarchy, abstraction levels, scope, endpoints, deployment environments, and citation paths/ranges/hashes. **The agent must determine whether the cited text supports the claim.** Observed roles or responsibilities may be supported by project declarations rather than executed behavior. Dynamic ordering is not automatically verified against runtime traces.

A change anywhere in a cited file changes its hash. Reassess the affected claim before refreshing citations. Blind hash replacement defeats this check. Generated `#L...` fragments use GitHub conventions; local viewers may not support line navigation. Verify file existence separately from ranges and hashes.

| Exit status | Meaning |
| --- | --- |
| 0 | Completed or validated successfully |
| 1 | Invalid input/model, incomplete analysis/comparison, stale output, drift review gate, or I/O failure |
| 2 | Invalid CLI arguments |

## similarity-rs and cargo-coupling

Use similarity-rs to investigate repeated responsibilities and cargo-coupling to investigate change propagation. Neither metric determines a C4 boundary by itself. Confirm tool versions, scope, public APIs, callers, and runtime isolation.

```sh
similarity-rs src --skip-test --threshold 0.90 --min-lines 10
cargo coupling . --exclude-tests --hotspots=10
```

Check installed `--help` first. Use `--no-git` only when history is unavailable and the target permits it. cargo-coupling itself requires history-based evaluation. Do not start refactoring merely because a documentation task found similar code.

## Examples and verification

```sh
cargo run --locked -- render
cargo run --locked -- render --check
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all --all-targets
```

The bundled [example documentation](docs/c4doc/README.md) demonstrates all seven supported views. Its inferred local deployment illustrates notation, not an observed production environment. Real projects should use only views that answer useful questions. Recheck example citations after implementation changes.

CI runs the tests on Linux, macOS, and Windows, checks Rust 1.100 compatibility, and
checks formatting, Clippy, and the packaged source. See [Releasing](docs/releasing.md)
for the publication steps and verification of an installed release.

## Sources of inspiration

- Simon Brown's *The C4 Model*, using the supplied local repository, including draft translations. Abstraction, view scope, notation, and modeling informed the design. Book text and images are not bundled.
- [C4 diagrams](https://c4model.com/diagrams): scope and view selection.
- [deepwiki-rs](https://github.com/sopaco/deepwiki-rs) and [smart-docs](https://github.com/sopaco/deepwiki-rs/blob/main/skills/smart-docs/SKILL.md) informed the [workflow for investigating one interaction at a time](docs/explore.md).
- [mizchi/similarity RustParser](https://github.com/mizchi/similarity/blob/main/crates/similarity-rs/src/rust_parser.rs): extracting functions, types, and source locations with tree-sitter. Similarity algorithms are not reimplemented.
- [Rust modules](https://doc.rust-lang.org/reference/items/modules.html) and [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html): structure and Cargo observations.

Independently implemented. MIT License.
