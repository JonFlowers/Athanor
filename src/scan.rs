mod files;
mod header;
mod model;

use serde::Serialize;
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

#[derive(Clone, Copy)]
pub enum Mode {
    Scan,
    Model,
    Project,
}

#[derive(Serialize)]
struct Artefact {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    title: String,
    status: Option<String>,
    path: String,
    #[serde(skip)]
    links: Vec<model::Link>,
    #[serde(skip)]
    agents: Option<yaml_rust2::Yaml>,
    #[serde(skip)]
    github: Option<yaml_rust2::Yaml>,
}

#[derive(Serialize)]
struct Diagnostic {
    path: String,
    code: &'static str,
    message: String,
}

#[derive(Default, Serialize)]
struct Inventory {
    artefacts: Vec<Artefact>,
    diagnostics: Vec<Diagnostic>,
}

fn inventory(root: &Path, mode: Mode) -> io::Result<Inventory> {
    let mut output = Inventory::default();
    let mut groups: BTreeMap<String, Vec<Artefact>> = BTreeMap::new();
    for path in files::candidates(root)? {
        let result = files::open(root, &path).and_then(|file| match file {
            Some(file) => header::read(file),
            None => Ok(None),
        });
        match result {
            Ok(None) => continue,
            Err(_) => output.diagnostics.push(Diagnostic {
                path,
                code: "read_error",
                message: "Cannot read document".into(),
            }),
            Ok(Some(header)) => match header::parse(&header, &path, mode) {
                Ok(entry) => groups.entry(entry.id.clone()).or_default().push(entry),
                Err(problem) => output.diagnostics.push(problem),
            },
        }
    }
    for (id, mut entries) in groups {
        if entries.len() == 1 {
            output.artefacts.append(&mut entries);
        } else {
            for entry in entries {
                output.diagnostics.push(Diagnostic {
                    path: entry.path,
                    code: "duplicate_id",
                    message: format!("Duplicate id {id:?}"),
                });
            }
        }
    }
    output.diagnostics.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(output)
}

fn print_inventory(root: &Path, mode: Mode) -> io::Result<ExitCode> {
    let output = inventory(root, mode)?;
    let mut stdout = io::stdout().lock();
    let complete = match mode {
        Mode::Scan => {
            serde_json::to_writer(&mut stdout, &output)?;
            output.diagnostics.is_empty()
        }
        Mode::Model | Mode::Project => {
            let model = model::resolve(&output);
            serde_json::to_writer(&mut stdout, &model)?;
            model.is_complete()
        }
    };
    writeln!(stdout)?;
    stdout.flush()?;
    Ok(if complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn run(root: &Path, mode: Mode) -> ExitCode {
    print_inventory(root, mode).unwrap_or_else(|err| {
        let _ = writeln!(io::stderr(), "Cannot scan {}: {err}", root.display());
        ExitCode::FAILURE
    })
}

pub(crate) fn check_root(root: &Path) -> io::Result<()> {
    files::candidates(root).map(drop)
}

pub(crate) fn model_bytes(root: &Path) -> io::Result<Vec<u8>> {
    let output = inventory(root, Mode::Model)?;
    Ok(serde_json::to_vec(&model::resolve(&output))?)
}

pub(crate) fn project(root: &Path) -> io::Result<(serde_json::Value, crate::agents::Declarations)> {
    let output = inventory(root, Mode::Project)?;
    let mut declarations = crate::agents::Declarations::default();
    for item in &output.artefacts {
        if let Some(field) = &item.github {
            declarations.github.add(&item.id, field);
        }
        if let Some(value) = &item.agents {
            declarations.add(&item.id, value);
        }
    }
    Ok((serde_json::to_value(model::resolve(&output))?, declarations))
}

#[cfg(unix)]
pub(crate) fn gitlinks(root: &Path) -> io::Result<Vec<std::path::PathBuf>> {
    files::gitlinks(root)
}
