//! Read one layer of a saved analysis at a time. All paths and locations refer
//! to the snapshot, even when the current checkout no longer exists.
use super::{Analysis, Call, Import, Item, Module, SourceRef};
use crate::{Error, Result, model::Model, source};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::Path,
};

mod evidence;

#[derive(Serialize)]
pub struct Exploration<'a> {
    schema_version: u32,
    source_root: &'a Path,
    pub complete: bool,
    diagnostics: &'a [String],
    summary: Summary,
    offset: usize,
    limit: usize,
    next_offset: Option<usize>,
    results: Results<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_matches: Option<Section<evidence::Match<'a>>>,
    limitations: &'static str,
}

#[derive(Serialize)]
struct Summary {
    files: usize,
    definitions: usize,
    calls: usize,
    unlinked: usize,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Results<'a> {
    Overview {
        targets: Section<EntryPoint<'a>>,
        modules: Section<&'a Module>,
        unlinked: Section<&'a String>,
    },
    Source {
        path: &'a str,
        modules: Section<&'a Module>,
        definitions: Section<Definition<'a>>,
        imports: Section<&'a Import>,
    },
    Symbol {
        name: &'a str,
        path: Option<&'a str>,
        definitions: Section<Definition<'a>>,
        call_sites: Section<Site<'a>>,
        related: Section<Related<'a>>,
        calls: Section<Site<'a>>,
    },
}

#[derive(Serialize)]
struct EntryPoint<'a> {
    package: &'a str,
    name: &'a str,
    kind: &'a [String],
    source: &'a str,
}

#[derive(Serialize)]
struct Definition<'a> {
    package: &'a str,
    target: &'a str,
    module: &'a str,
    name: &'a str,
    kind: &'a str,
    owner: Option<&'a str>,
    signature: &'a str,
    visibility: &'a str,
    attributes: &'a [String],
    source: &'a SourceRef,
}

impl<'a> From<&'a Item> for Definition<'a> {
    fn from(item: &'a Item) -> Self {
        Self {
            package: &item.package,
            target: &item.target,
            module: &item.module,
            name: &item.name,
            kind: &item.kind,
            owner: item.owner.as_deref(),
            signature: &item.signature,
            visibility: &item.visibility,
            attributes: &item.attributes,
            source: &item.source,
        }
    }
}

#[derive(Serialize)]
struct Site<'a> {
    package: &'a str,
    target: &'a str,
    module: &'a str,
    owner: Option<&'a str>,
    caller: &'a str,
    source: &'a SourceRef,
    line: u64,
    expression: &'a str,
}

fn sites(item: &Item) -> impl Iterator<Item = Site<'_>> {
    item.calls.iter().map(|Call { line, expression }| Site {
        package: &item.package,
        target: &item.target,
        module: &item.module,
        owner: item.owner.as_deref(),
        caller: &item.name,
        source: &item.source,
        line: *line,
        expression,
    })
}

fn last_name(expression: &str) -> &str {
    expression
        .rsplit(['.', ':'])
        .next()
        .unwrap_or_default()
        .trim()
}

#[derive(Serialize)]
struct Related<'a> {
    name: &'a str,
    calls: usize,
    definitions: usize,
    source: Option<&'a SourceRef>,
}

// Summarize the full selection before paging. A single observed definition
// supplies a reading location, even though dispatch remains unknown.
fn related<'a>(
    saved: &'a Analysis,
    selected: impl Iterator<Item = &'a Item>,
) -> impl Iterator<Item = Related<'a>> {
    let mut names = BTreeMap::new();
    for call in selected.flat_map(|item| &item.calls) {
        let name = last_name(&call.expression);
        names
            .entry(name)
            .or_insert(Related {
                name,
                calls: 0,
                definitions: 0,
                source: None,
            })
            .calls += 1;
    }
    for item in &saved.items {
        if let Some(entry) = names.get_mut(item.name.as_str()) {
            entry.definitions += 1;
            entry.source = (entry.definitions == 1).then_some(&item.source);
        }
    }
    names.into_values().filter(|entry| entry.definitions > 0)
}

#[derive(Serialize)]
struct Section<T> {
    total: usize,
    entries: Vec<T>,
}

struct Page {
    offset: usize,
    limit: usize,
    next: Option<usize>,
}

impl Page {
    fn section<T>(&mut self, entries: impl Iterator<Item = T>) -> Section<T> {
        let mut section = Section {
            total: 0,
            entries: Vec::new(),
        };
        for entry in entries {
            if section.total >= self.offset {
                if section.entries.len() < self.limit {
                    section.entries.push(entry);
                } else {
                    self.next = Some(self.offset + self.limit);
                }
            }
            section.total += 1;
        }
        section
    }
}

/// Keep Cargo target contexts distinct. A name match identifies an expression
/// worth reading, even if the receiver type or the import resolves elsewhere.
pub fn lookup<'a>(
    saved: &'a Analysis,
    model: Option<&'a Model>,
    path: Option<&'a str>,
    symbol: Option<&'a str>,
    limit: usize,
    offset: usize,
) -> Result<Exploration<'a>> {
    if saved.schema_version != 1 {
        return Err(Error::Invalid(format!(
            "unsupported analysis schema_version: {}",
            saved.schema_version
        )));
    }
    if !(1..=100).contains(&limit) {
        return Err(Error::Invalid(
            "The section limit must be between 1 and 100.".into(),
        ));
    }
    // A missing file or name may itself be a consequence of failed traversal.
    // Preserve the original diagnostics even for an empty result.
    let complete = saved.complete && saved.diagnostics.is_empty();
    let files: BTreeSet<_> = saved
        .modules
        .iter()
        .map(|m| m.source.path.as_str())
        .collect();
    if let Some(path) = path {
        source::validate_relative(path)?;
        if complete && saved.unlinked_rust_files.iter().any(|file| file == path) {
            return Err(Error::Invalid(format!(
                "{path} is unlinked. Check the selected targets, module declarations and diagnostics."
            )));
        }
        if complete && !files.contains(path) {
            return Err(Error::Invalid(format!(
                "No module recorded for {path}. Omit --source to list paths relative to source_root."
            )));
        }
    }
    let mut page = Page {
        offset,
        limit,
        next: None,
    };
    let selected = saved.items.iter().filter(|item| {
        path.is_none_or(|file| item.source.path == file)
            && symbol.is_none_or(|name| item.name == name)
    });
    let results = if let Some(name) = symbol {
        if name.is_empty()
            || name.contains(['.', ':'])
            || name.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(Error::Invalid(
                "Use an unqualified item name with --symbol, e.g. run.".into(),
            ));
        }
        let definitions = page.section(selected.clone().map(Definition::from));
        // Search callers independently of the file filter. Do not attach an
        // ambiguous site to a specific definition, even if only one is visible.
        let call_sites = page.section(
            saved
                .items
                .iter()
                .flat_map(sites)
                .filter(|site| last_name(site.expression) == name),
        );
        if complete && definitions.total == 0 && call_sites.total == 0 {
            return Err(Error::Invalid(format!(
                "No matching definitions or call sites for {name:?}. Check the spelling and analysis scope."
            )));
        }
        Results::Symbol {
            name,
            path,
            definitions,
            call_sites,
            related: page.section(related(saved, selected.clone())),
            calls: page.section(selected.flat_map(sites)),
        }
    } else if let Some(path) = path {
        Results::Source {
            path,
            modules: page.section(saved.modules.iter().filter(|m| m.source.path == path)),
            definitions: page.section(selected.map(Definition::from)),
            imports: page.section(saved.imports.iter().filter(|i| i.source.path == path)),
        }
    } else {
        Results::Overview {
            targets: page.section(saved.packages.iter().flat_map(|package| {
                package.targets.iter().map(|target| EntryPoint {
                    package: &package.name,
                    name: &target.name,
                    kind: &target.kind,
                    source: &target.source,
                })
            })),
            modules: page.section(saved.modules.iter()),
            unlinked: page.section(saved.unlinked_rust_files.iter()),
        }
    };
    let model_matches = model
        .map(|model| evidence::matches(model, saved, path, symbol))
        .transpose()?
        .map(|matches| page.section(matches.into_iter()));
    Ok(Exploration {
        schema_version: 1,
        source_root: &saved.source_root,
        complete,
        diagnostics: &saved.diagnostics,
        summary: Summary {
            files: files.len(),
            definitions: saved.items.len(),
            calls: saved.items.iter().map(|item| item.calls.len()).sum(),
            unlinked: saved.unlinked_rust_files.len(),
        },
        offset,
        limit,
        next_offset: page.next,
        results,
        model_matches,
        limitations: "Saved syntax only. Even a single name match can refer to a different definition. Verify imports, receiver types, cfg conditions and current source before citing.",
    })
}

fn plain(text: &str) -> String {
    text.replace(char::is_control, " ")
}

impl<T> Section<T> {
    fn show(
        &self,
        f: &mut fmt::Formatter<'_>,
        title: &str,
        row: impl Fn(&T) -> String,
    ) -> fmt::Result {
        writeln!(
            f,
            "\n{title} ({} shown of {})",
            self.entries.len(),
            self.total
        )?;
        for entry in &self.entries {
            writeln!(f, "  {}", plain(&row(entry)))?;
        }
        Ok(())
    }
}

fn module_row(module: &&Module) -> String {
    format!(
        "{}  {} {} {}",
        module.source.path, module.package, module.target, module.module
    )
}

fn definition_row(item: &Definition<'_>) -> String {
    let src = item.source;
    let signature = item
        .attributes
        .iter()
        .map(String::as_str)
        .chain(item.owner)
        .chain([item.signature])
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "{}:{}-{}  {} {}  {}",
        src.path, src.start_line, src.end_line, item.package, item.target, signature
    )
}

fn site_row(site: &Site<'_>) -> String {
    format!(
        "{}:{}  {} {}  {} → {}",
        site.source.path, site.line, site.package, site.target, site.caller, site.expression
    )
}

impl fmt::Display for Exploration<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", plain(&self.source_root.to_string_lossy()))?;
        let summary = &self.summary;
        writeln!(
            f,
            "{} Rust files, {} definitions, {} call expressions, {} unlinked files",
            summary.files, summary.definitions, summary.calls, summary.unlinked
        )?;
        if !self.complete {
            writeln!(
                f,
                "Incomplete analysis. Review diagnostics and collect a new snapshot."
            )?;
            for diagnostic in self.diagnostics {
                writeln!(f, "  {}", plain(diagnostic))?;
            }
        }
        match &self.results {
            Results::Overview {
                targets,
                modules,
                unlinked,
            } => {
                targets.show(f, "Cargo targets", |t| {
                    format!(
                        "{} {}:{}  {}",
                        t.package,
                        t.kind.join("+"),
                        t.name,
                        t.source
                    )
                })?;
                modules.show(f, "Modules", module_row)?;
                unlinked.show(f, "Unlinked Rust files", |path| path.to_string())?;
                writeln!(
                    f,
                    "\nUse --source PATH for definitions and imports or --symbol NAME for calls."
                )?;
            }
            Results::Source {
                modules,
                definitions,
                imports,
                ..
            } => {
                modules.show(f, "Modules", module_row)?;
                definitions.show(f, "Definitions", definition_row)?;
                imports.show(f, "Imports", |i| {
                    format!(
                        "{}:{}  {} {}",
                        i.source.path,
                        i.source.start_line,
                        i.attributes.join(" "),
                        i.expression
                    )
                })?;
                writeln!(f, "\nAdd --symbol NAME to follow a definition's calls.")?;
            }
            Results::Symbol {
                definitions,
                call_sites,
                related,
                calls,
                ..
            } => {
                definitions.show(f, "Matching definitions", definition_row)?;
                call_sites.show(
                    f,
                    "Possible call sites (same name anywhere in the snapshot)",
                    site_row,
                )?;
                related.show(
                    f,
                    "Called names with local definitions (unresolved)",
                    |entry| {
                        let location = match entry.source {
                            Some(src) => {
                                format!("{}:{}-{}", src.path, src.start_line, src.end_line)
                            }
                            None => format!("{} definitions", entry.definitions),
                        };
                        format!("{}  {location}  (calls: {})", entry.name, entry.calls)
                    },
                )?;
                calls.show(f, "Calls inside matching definitions", site_row)?;
                if definitions.total > 1 {
                    writeln!(
                        f,
                        "\nUse --source PATH to narrow the definitions and their calls."
                    )?;
                }
                writeln!(
                    f,
                    "\nUse --symbol NAME without --source to inspect another name."
                )?;
            }
        }
        if let Some(matches) = &self.model_matches {
            matches.show(f, "C4 citations in visible views", ToString::to_string)?;
            writeln!(
                f,
                "Check these claims with cargo c4doc guide and verify current sources with cargo c4doc check."
            )?;
        }
        if let Some(next) = self.next_offset {
            writeln!(f, "\nContinue with --offset {next} --limit {}.", self.limit)?;
        }
        writeln!(f, "\n{}", self.limitations)
    }
}
