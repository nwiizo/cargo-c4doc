# What should a reader be able to do with a C4 guide?

A maintainer opens a failed documentation check. There is a stale source citation and
someone may have corrected the generated Markdown by hand. Starting with a tour of the
whole system delays the first decision. Can the maintainer regenerate safely? The
[render sequence](../examples/docs/render_flow.md) shows where the checks happen.
The [component page](../examples/docs/components.md) points to their implementations.
The same two pages can serve a newcomer in a different order.

This review uses the [Christensen Institute's Jobs to Be Done framework](https://www.christenseninstitute.org/theory/jobs-to-be-done/)
to ask what progress someone seeks in a particular situation. A successful update has
several dimensions. The guide must match the current source. The maintainer wants
confidence that a colleague's corrections will survive and a way to show that colleague
what changed. A clean build answers only part of that concern.

## Five tasks and the evidence behind them

These are design hypotheses derived from documented workflows and observed failures.
We have no interview data or measured completion times. Each row gives a way to test the
hypothesis by watching a reader work. A need that cannot be met by reading a diagram
should lead to a command, an inspection or a question for the owner.

| Situation | Decision and shortest useful path | How to tell whether the guide helped |
| --- | --- | --- |
| A teammate needs their first guide to a Rust checkout | `first_guide` goes from the author's role to what runs inside and outside the tool | The teammate can distinguish an external command from a linked library and point out which claims still lack direct evidence. |
| A source change invalidated a citation | `update_guide` starts with validation and publication, then locates the responsible code | The maintainer can compare a fresh preview, account for manual edits and run the final checks without overwriting the original. |
| An expected module is missing | `trace_module` starts with Cargo target selection and follows the selected source into traversal | The investigator can show whether the expected target was selected, then name a module, an unlinked file or a diagnostic to investigate. |
| A Poppo user is replacing the app with a timer paused | `keep_history` goes directly to the shared store | The user can compare the timer and a known day's report before and after the update, and knows which directory to check if history seems empty. |
| Focus began in an existing Rex pane | `explain_start` follows an event into a saved session, then checks the store | The user can distinguish a process launch from a new Working interval, explain the idle check and locate the saved trigger. |

The first three paths are in the [bundled model](c4.json). See the
[original legend problem](https://github.com/nwiizo/cargo-c4doc/issues/2) and the
[temporary preview failure](https://github.com/nwiizo/cargo-c4doc/issues/3) for examples
of what can interrupt a review. The Poppo tasks use its
[upgrade instructions](https://github.com/nwiizo/poppo/blob/8046cb1271234d2c9dd51356bc19bdbe4ab7179d/README.md#update-or-remove)
and [user stories](https://github.com/nwiizo/poppo/blob/8046cb1271234d2c9dd51356bc19bdbe4ab7179d/USER_STORIES.md)
01, 02, 04 and 15. The updated Poppo guide lives in that project's checkout.

## How each chapter changes a decision

Line references below are to the English files in the supplied book checkout. The
specific CLI behavior, examples and checks are our application of the material.

### 1. Communication · Can someone explain the picture without the author?

A user looking for missing history might open a diagnostic log. A diagram with two
file names and arrows labeled “writes” leaves that choice unresolved. Name the data
each store retains. In Poppo, the timer and saved sessions belong to `state.json`.
The rotating `poppo.jsonl` contains diagnostic events. The consequence is practical.
Check the macOS account and `POPPO_HOME` before assuming a replacement app deleted data.

Hand the reader the exported diagram without its surrounding page. Ask which file
they would inspect and why. If the answer depends on color, the author or a guessed
abbreviation, revise the responsibility or arrow first. Put the recovery procedure
in reading notes. See `ch01.md` lines 39–55 and 151–175.

### 2. Abstractions · What deserves a boundary?

Start with the capability someone relies on. Then ask which applications execute
independently, which stores have a meaningful lifetime, and which responsibilities
collaborate inside the application. A count of processes can split modes of one program
or hide isolated applications sharing a runtime. A Cargo workspace can do both.

In [cargo-c4doc](../examples/docs/containers.md), the linked parser participates
inside the CLI. The CLI invokes Cargo for metadata. Inspect the
[subprocess call](../src/rust_analysis.rs#L128-L152) to substantiate that distinction.
For a library without an inspected host, document the interface and leave the host
open. Revisit the boundary if a separate service takes over parsing. See `ch02.md`
lines 63–79, 101–146 and 231–258.

### 3. System Context · Who makes the architectural claim?

When a new author sees an analysis report, they may assume its list of targets already
defines the architecture. The [Context page](../examples/docs/context.md) assigns
interpretation to the author working with a coding agent. The tool collects observations
and checks the resulting model. Protocols and parser details can wait.

Choose one focal system and include the roles and direct collaborators needed to answer
this question. After filtering, verify that the system is still visible and that an
arrow describes the interaction a reader came to understand. The validator rejects a
missing focus and warns about a disconnected focus in a multi-element Context view.
It cannot tell whether a missing partner changes the story. See `ch03.md` lines 13–69
and 91–103.

### 4. Containers · What survives replacing the executable?

Keep the same user and system boundary while exposing the applications and stores
behind the behavior. Poppo's menu bar and CLI are two ways into one application.
Either can read the timer. A state change takes a file lock and replaces the state file
after writing. That store lives outside the app bundle. A second installation pointed
at a different directory can therefore look like a fresh start.

Use a known day with a saved session. Compare `poppo status` and
`poppo report --date YYYY-MM-DD` before and after the replacement. State the account
and directory assumptions. The lock describes coordination between writers, and the
directory explains persistence across upgrades. Neither detail alone establishes the
other. See `ch04.md` lines 13–34, 45–83 and 171–188.

### 5. Components · Which check should change?

A valid model can still fail publication. Trace the
[component interactions](../examples/docs/components.md) from command dispatch through
rendering to model validation. Publication separately decides whether the destination
can be replaced. A stale source hash belongs with validation. An edited output file
belongs with publication. Changing the hash checker cannot preserve a handwritten edit.

Select the responsibilities inside one Container and describe the interfaces between
them. An optional enclosing system frame can explain other visible Containers. For a
responsibility spanning files, use a [mapping](../examples/docs/evidence.md#implementation-validation)
to explain each contribution and its coverage. Skip this level for a store when no
internal design decision needs explanation. See `ch05.md` lines 43–89 and 115–127.

### 6. Code · Where did traversal stop?

When a target exists but its module seems absent, follow the
[entry function and walker](../examples/docs/code.md) inside one Component. In this
checkout, `src/render/guide.rs` is reached from the library target through
`crate::render::guide`. Looking only at the binary root can mislead an investigator.
Compare the selected target, module path, unlinked files and diagnostics in `analyze`.
An unlinked file can be a test or build input.

Use public and internal labels relative to the Component interface. Confirm parent
modules and re-exports before promising that an item is callable by clients. Written
visibility and syntactic calls cannot prove that a runtime path executes. Stop once
the reader has the relevant entry point. See `ch06.md` lines 13–38, 44–58 and 72–81.

### 7. Dynamic diagrams · What actually triggered this session?

A menu bar app subscribes to Rex events once and then receives many notifications.
Drawing each notification as the reply to a request suggests a one-to-one exchange.
Poppo now uses separate relationships for subscribing and receiving events. In the
successful launch scenario a loop groups later status changes. A transition into
Working in an existing pane is another possible trigger. Repeated progress during
that interval does not establish a new start.

Compare this with [rendering](../examples/docs/render_flow.md), where the prepared
documents really are returned to the caller. Use `response: true` for that return.
Use separate lifelines when instance identity affects the outcome. To investigate a
real timer, inspect the saved origin in the report. Static relationship citations
alone cannot establish the order of an individual run. See `ch07.md` lines 15–52,
65–82 and 89–104.

### 8. Deployment · Which machine is known to run the software?

A logical CLI can run on many machines. A reviewer checking an installation needs
one named environment, the hosting hierarchy and the instances in that environment.
Keep a host separate from an infrastructure service that participates in traffic.
Nesting explains placement. A network arrow requires evidence of communication.
If several systems share a host, a Deployment view can omit a focal system and keep
the shared ancestors visible.

In the [workstation example](../examples/docs/deployment.md), both the host and the
CLI instance are explicitly inferred. `check --strict` surfaces those assumptions.
The legend describes nesting and the styles actually drawn. Before relying on this
page for operations, replace the example with inspected deployment evidence and
verify the environment, instance references and configured scale. See `ch08.md`
lines 13–19, 42–70, 82, 139–141 and 178.

### 9. System Landscape · Which system should I investigate first?

The original example repeated the same author and tool as the Context page. That
picture could not explain who supplies the target list. The
[new Landscape](../examples/docs/landscape.md) spans the tools involved in selecting
Rust entry points. Cargo supplies workspace metadata. cargo-c4doc selects what to
explore. A metadata error calls for checking the manifest and Cargo output before
debugging the walker.

Name the activity or group that bounds the map. Reuse the same system IDs across
views and select the peers involved in that activity. Avoid assigning one focal system
to the landscape. For `trace_module`, the next useful page is the Code view. Readers
can bypass unrelated details about document publication. See `ch09.md` lines 13–47
and 63–84.

### 10. Notation · What can the reader still see at README width?

A legend can obscure the action it explains. Count the styles after filtering and
keep separate inventories for boxes, arrows and hosting labels. A view of observed
boxes may still contain an inferred arrow. Sequence arrows convey a different
distinction. Preserve solid interactions and dashed replies even when all evidence
is observed. Check every nested branch before moving a shared classification into
the key. If a branch differs, label every message.

At the same Mermaid CLI 12.2.0 size setting of 1100, the Poppo storage legend went
from 486 of 1,501 SVG height units to 213 of 1,228. The sequence width went from
2,213.5 to 1,705.5 with the renderer change on the original model and to 1,521.5
after editing the scenario. These measurements describe layout. To test comprehension,
ask the reader to identify the event sender and distinguish a return from a notification
in a monochrome export. Verify the full references on each Markdown row. See
`ch10.md` lines 13–31, 45–103, 131–158 and 184–243.

### 11. Beyond the basics · Which dependency would a change disturb?

Names drift. One Component can span several modules, and one module can serve several
responsibilities. Record why each implementation range contributes to a Component and
where the mapping stops. A file lookup can then identify relevant pages even while
hashes are stale. A new file has no such reverse link. Use [observation drift](drift.md)
and inspect the diff to find additions outside the existing model.

Apply the same test to ownership and data. A shared database server does not establish
a shared schema. Two teams using the same broker may depend on different topics.
Ask who can publish, retain, replay or change the contract. Show a queue or topic
as a store when its lifetime matters to the decision. Poppo's inspected event stream
supports describing a channel on an arrow. It does not establish a durable queue.
Team membership can be a perspective across existing boundaries. If a device or
external service has no inspected integration, record the open question before
drawing it. See `ch11.md` lines 8–76, 88–94, 154–176, 227–253 and 286–334.

### 12. Practice · How can the guide stay useful after the next edit?

Keep one reviewed model per edition outside the generated directory. Declare a
task's situation, goal, view order and completion criterion once. Reuse stable IDs
across tasks. If a reader needs another ownership perspective, project the relevant
elements into a smaller view. If the decision depends on history or rejected options,
link a decision record from the surrounding documentation. Generated diagrams cannot
recover the discussion that motivated a change.

Try this review loop in the cargo-c4doc checkout with the matching CLI.

```sh
cargo c4doc guide --source src/render.rs
cargo c4doc guide --job update_guide
cargo c4doc check docs/c4.json --root . --json
cargo c4doc render docs/c4.json --root . --output examples/docs --check
```

If the source check fails, inspect the changed claim before refreshing the citation.
If publication fails, preserve the original and compare a
[fresh preview](../README.md#preview-a-guide-on-macos). If both checks pass, ask what
changed outside the cited files. Compare saved analyses with the same package selection.
Finally, ask a reader to attempt the task. Remove a page from that route if skipping it
changes no decision. See `ch12.md` lines 14–24, 68–95, 101–160, 178–194 and 211–222.

## Appendix · Review one exported diagram and one complete task

| Inspect | CLI or test coverage | Reader check |
| --- | --- | --- |
| Whole diagram | Title includes type, scope and any environment. Regression tests check visible styles. | At the actual display size, identify what is in scope. Explain every distinction in the key without consulting the author. |
| Elements | IDs, containment, required technology and citations are validated. | Name each responsibility. Check whether size, color or shape implies an unintended ranking. Expand unfamiliar abbreviations. |
| Relationships | Endpoints, scope and evidence are validated. Generic labels draw warnings. | Read each label from sender to receiver. Confirm intent, transport where relevant, and whether a return really answers the initiating call. |
| Task | Jobs require distinct known views and nonblank text. Tests cover order and source filtering. | Start from the situation. Follow the links and perform the final check. Record the first unanswered question and revise the model. |

The first three rows apply `app01.md` lines 5–34. The fourth tests the reader workflow
introduced here. [CLI regression tests](../tests/cli.rs) exercise automated checks.
An exported SVG cannot demonstrate that a reader understood it.

## Review inputs

Reviewed 2026-12-17. The supplied `the-c4-model` checkout was at
`5540b6d0cee0658757bcd7e587981dc98010a1cb` with local additions. To identify the
actual chapter files, running `shasum -a 256 app01.md ch??.md | shasum -a 256` in
`content/en` produced `6388b894f4e19cc6bc3be4be42de2ed0daed0eeeeab5e2e0fafdb8e6330ce85f`.
The book and its illustrations are external inputs. The
[earlier review](c4-alignment.md) records the original implementation decisions.
