//! Join recorded C4 evidence to a Rust selection before either is paged.
use super::{Analysis, Model, Result, SourceRef, last_name};
use crate::render::guide::{Citation, Index};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum MatchBy {
    File,
    Definition,
    CallSite,
    HashMismatch,
}

#[derive(Serialize)]
pub(super) struct Match<'a> {
    #[serde(flatten)]
    citation: Citation<'a>,
    matched_by: MatchBy,
    views: Vec<&'a str>,
    jobs: Vec<&'a str>,
}

#[derive(Default)]
struct File<'a> {
    digest: &'a str,
    definitions: Vec<(u64, u64)>,
    calls: BTreeSet<u64>,
}

impl File<'_> {
    fn overlaps(&self, source: &SourceRef, whole_file: bool) -> Option<MatchBy> {
        if self.digest != source.sha256
            || self.digest.len() != 64
            || !self.digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(MatchBy::HashMismatch);
        }
        if whole_file {
            return Some(MatchBy::File);
        }
        if self
            .definitions
            .iter()
            .any(|&(start, end)| start <= source.end_line && end >= source.start_line)
        {
            return Some(MatchBy::Definition);
        }
        self.calls
            .range(source.start_line..=source.end_line)
            .next()
            .map(|_| MatchBy::CallSite)
    }
}

pub(super) fn matches<'a>(
    model: &'a Model,
    saved: &Analysis,
    path: Option<&str>,
    symbol: Option<&str>,
) -> Result<Vec<Match<'a>>> {
    let index = Index::new(model)?;
    let mut files = BTreeMap::<&str, File<'_>>::new();
    let selected = |source: &SourceRef| path.is_none_or(|file| file == source.path);
    if let Some(name) = symbol {
        for item in &saved.items {
            let src = &item.source;
            let definition = item.name == name && selected(src);
            let mut calls = item
                .calls
                .iter()
                .filter(|call| last_name(&call.expression) == name)
                .peekable();
            if !definition && calls.peek().is_none() {
                continue;
            }
            let file = files.entry(&src.path).or_default();
            file.digest = &src.sha256;
            if definition {
                file.definitions.push((src.start_line, src.end_line));
            }
            file.calls.extend(calls.map(|call| call.line));
        }
    } else {
        for module in &saved.modules {
            if selected(&module.source) {
                files.entry(&module.source.path).or_default().digest = &module.source.sha256;
            }
        }
    }

    let mut matches = BTreeMap::new();
    for view in &model.views {
        for citation in index.citations(view) {
            let src = citation.source;
            let Some(matched_by) = files
                .get(src.path.as_str())
                .and_then(|file| file.overlaps(src, symbol.is_none()))
            else {
                continue;
            };
            let key = (
                &src.path,
                src.start_line,
                src.end_line,
                &src.sha256,
                citation.kind,
                citation.id,
                citation.description,
            );
            let entry = matches.entry(key).or_insert_with(|| Match {
                citation,
                matched_by,
                views: Vec::new(),
                jobs: Vec::new(),
            });
            if entry.views.last() != Some(&view.id.as_str()) {
                entry.views.push(&view.id);
            }
        }
    }
    for entry in matches.values_mut() {
        entry.jobs = model
            .jobs
            .iter()
            .filter(|job| {
                job.views
                    .iter()
                    .any(|id| entry.views.contains(&id.as_str()))
            })
            .map(|job| job.id.as_str())
            .collect();
    }
    Ok(matches.into_values().collect())
}

impl fmt::Display for Match<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let claim = &self.citation;
        let src = claim.source;
        let label = match self.matched_by {
            MatchBy::File => "file",
            MatchBy::Definition => "definition",
            MatchBy::CallSite => "possible call site",
            MatchBy::HashMismatch => "hash mismatch, path only",
        };
        write!(
            f,
            "{}:{}-{} [{}] {}:{}  {}  → {}.md",
            src.path,
            src.start_line,
            src.end_line,
            label,
            claim.kind,
            claim.id,
            claim.description,
            self.views.join(".md, ")
        )?;
        if !self.jobs.is_empty() {
            write!(f, "  (jobs: {})", self.jobs.join(", "))?;
        }
        Ok(())
    }
}
