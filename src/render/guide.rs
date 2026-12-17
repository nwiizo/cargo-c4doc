//! Navigate recorded views without requiring an unchanged source checkout.
use super::{ScenarioEvent, scenario_events};
use crate::{Error, Result, check, model::*, source};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

#[derive(Serialize)]
pub struct Guide<'a> {
    schema_version: u32,
    jobs: Vec<&'a Job>,
    views: Vec<Page<'a>>,
    limitations: &'static str,
    #[serde(skip)]
    show_notes: bool,
    #[serde(skip)]
    show_sources: bool,
}

#[derive(Serialize)]
struct Page<'a> {
    id: &'a str,
    title: &'a str,
    description: &'a str,
    notes: &'a [String],
    sources: Vec<&'a SourceRef>,
}

/// Return matching pages in authored order. Source matches cover visible citations
/// and implementation mappings, including interactions inside scenario blocks.
pub fn lookup<'a>(model: &'a Model, job: Option<&str>, source: Option<&str>) -> Result<Guide<'a>> {
    if let Some(path) = source {
        source::validate_relative(path)?;
    }
    let report = check::validate_model(model, None);
    if let Some(error) = report.errors.first() {
        return Err(Error::Invalid(format!(
            "{}: {}",
            error.location, error.message
        )));
    }
    let elements: BTreeMap<_, _> = model.elements.iter().map(|e| (e.id.as_str(), e)).collect();
    let relationships: BTreeMap<_, _> = model
        .relationships
        .iter()
        .map(|r| (r.id.as_str(), r))
        .collect();
    let route = if let Some(id) = job {
        let task = model.jobs.iter().find(|j| j.id == id).ok_or_else(|| {
            Error::Invalid(format!(
                "Unknown job {id:?}. Run cargo c4doc guide without --job to list jobs."
            ))
        })?;
        let by_id: BTreeMap<_, _> = model.views.iter().map(|v| (&v.id, v)).collect();
        task.views.iter().map(|id| by_id[id]).collect()
    } else {
        model.views.iter().collect::<Vec<_>>()
    };
    let mut views = Vec::new();
    for original in route {
        let view = original.projected(&elements, &relationships);
        let mut scenario = Vec::new();
        scenario_events(&view.steps, &mut scenario);
        let steps = scenario.iter().filter_map(|event| match event {
            ScenarioEvent::Step(step) => Some(&step.relationship),
            _ => None,
        });
        let nodes = view.elements.iter().flat_map(|id| {
            let e = elements[id.as_str()];
            e.evidence
                .sources()
                .iter()
                .chain(e.mapped_entries().iter().map(|m| &m.source))
        });
        let edges = view
            .relationships
            .iter()
            .chain(steps)
            .flat_map(|id| relationships[id.as_str()].evidence.sources());
        let mut sources: Vec<_> = nodes
            .chain(edges)
            .filter(|citation| source.is_none_or(|path| citation.path == path))
            .collect();
        if source.is_some() && sources.is_empty() {
            continue;
        }
        sources.sort_unstable_by_key(|s| (&s.path, s.start_line, s.end_line));
        sources.dedup_by_key(|s| (&s.path, s.start_line, s.end_line));
        views.push(Page {
            id: &original.id,
            title: &original.title,
            description: &original.description,
            notes: &original.notes,
            sources,
        });
    }
    if let Some(path) = source
        && views.is_empty()
    {
        return Err(Error::Invalid(format!(
            "No selected view cites {path}. Review uncited changes with cargo c4doc drift."
        )));
    }
    let selected: BTreeSet<_> = views.iter().map(|page| page.id).collect();
    let jobs = model
        .jobs
        .iter()
        .filter(|j| {
            job.is_none_or(|id| id == j.id)
                && j.views.iter().any(|id| selected.contains(id.as_str()))
        })
        .collect();
    Ok(Guide {
        schema_version: 1,
        jobs,
        views,
        show_notes: job.is_some(),
        show_sources: source.is_some(),
        limitations: "Recorded citations may be stale or incomplete. Run cargo c4doc check against the current source.",
    })
}

impl fmt::Display for Guide<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plain = |s: &str| s.replace(char::is_control, " ");
        for job in &self.jobs {
            writeln!(f, "[{}] {}", job.id, plain(&job.goal))?;
            writeln!(f, "  {}", plain(&job.when))?;
            writeln!(
                f,
                "  {}\n  Done when {}\n",
                job.views.join(" → "),
                plain(&job.done_when)
            )?;
        }
        for page in &self.views {
            writeln!(
                f,
                "{}.md  {}\n  {}",
                page.id,
                plain(page.title),
                plain(page.description)
            )?;
            if self.show_notes {
                for note in page.notes {
                    writeln!(f, "  {}", plain(note))?;
                }
            }
            if page.sources.is_empty() {
                writeln!(
                    f,
                    "  No source citations. Review the assumptions on this page."
                )?;
            }
            if !self.show_sources {
                continue;
            }
            for citation in &page.sources {
                writeln!(
                    f,
                    "  {}:{}-{}",
                    citation.path, citation.start_line, citation.end_line
                )?;
            }
        }
        if !self.show_notes && !self.jobs.is_empty() {
            writeln!(f, "\nUse --job ID for reading notes.")?;
        }
        if !self.show_sources {
            writeln!(
                f,
                "Use --source PATH for matching line ranges or --json for all recorded citations in these views."
            )?;
        }
        writeln!(f, "\n{}", self.limitations)
    }
}
