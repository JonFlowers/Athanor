mod files;
mod header;

use serde::Serialize;
use std::{
    collections::BTreeMap,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

#[derive(Serialize)]
struct Artefact {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    title: String,
    status: Option<String>,
    path: String,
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

fn inventory(root: &Path) -> io::Result<Inventory> {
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
            Ok(Some(header)) => match header::parse(&header, &path) {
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

fn print_inventory(root: &Path) -> io::Result<ExitCode> {
    let output = inventory(root)?;
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &output)?;
    writeln!(stdout)?;
    stdout.flush()?;
    Ok(if output.diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn run(root: &Path) -> ExitCode {
    print_inventory(root).unwrap_or_else(|err| {
        let _ = writeln!(io::stderr(), "Cannot scan {}: {err}", root.display());
        ExitCode::FAILURE
    })
}
