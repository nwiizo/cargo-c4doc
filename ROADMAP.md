# Find the architectural view affected by a source change

A reviewer with a filename needs to connect the edited code to a documented
view and tell which relationships still need evidence.

## v0.2.0

Put the guide, analysis and exploration sequence in `cargo c4doc --help`.
Identify the installed build from the nested invocation with
`cargo c4doc guide --version`. Check that version lookup needs no model
and that the guide and observations agree on a known source file.

## Next

Explain why a queried source file is absent. Cover an excluded target,
a renamed file and an unmodeled module. Offer a narrower evidence query for
each case. Keep hand-authored model changes separate from generated output.
