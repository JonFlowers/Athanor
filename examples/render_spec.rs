// Render the repository's annotated SPEC-001 YAML for readers.
use std::{error::Error, fmt::Write};
use yaml_rust2::{Yaml, YamlLoader};

fn text(value: &Yaml) -> Result<&str, &'static str> {
    value.as_str().ok_or("expected text in SPEC-001.yaml")
}

fn main() -> Result<(), Box<dyn Error>> {
    let source = include_str!("../specs/SPEC-001.yaml");
    let documents = YamlLoader::load_from_str(source)?;
    let [spec] = documents.as_slice() else {
        return Err("expected one specification".into());
    };
    let mut page = format!("# {} · {}\n\n", text(&spec["id"])?, text(&spec["title"])?);
    page.push_str("Generated from [SPEC-001.yaml](SPEC-001.yaml) · [Acceptance tests](../tests/acceptance.rs)\n\n");
    writeln!(
        page,
        "## User story\n\n{}\n\n## Examples",
        text(&spec["user_story"])?
    )?;

    // YAML loaders discard comments. Each scenario title precedes its test reference.
    let lines: Vec<_> = source.lines().map(str::trim).collect();
    let titles: Vec<_> = lines
        .windows(2)
        .filter(|pair| pair[1].starts_with("# Test: "))
        .filter_map(|pair| pair[0].strip_prefix("# "))
        .collect();
    let examples = spec["examples"].as_vec().ok_or("missing examples")?;
    if titles.len() != examples.len() {
        return Err("give each example a title and a Test comment".into());
    }
    for (title, example) in titles.into_iter().zip(examples) {
        writeln!(page, "\n### {title}\n")?;
        for (label, key) in [("Given", "given"), ("When", "when"), ("Then", "then")] {
            writeln!(page, "- **{label}** {}", text(&example[key])?)?;
        }
    }

    // Keep the constraint groups used in the annotated source.
    page.push_str("\n## Constraints\n");
    let mut items = spec["constraints"]
        .as_vec()
        .ok_or("missing constraints")?
        .iter();
    let section = source
        .split_once("\nconstraints:")
        .ok_or("missing constraints block")?
        .1;
    for line in section
        .lines()
        .skip(1)
        .take_while(|s| s.is_empty() || s.starts_with(' '))
    {
        if let Some(title) = line.strip_prefix("  # ") {
            writeln!(page, "\n### {title}\n")?;
        } else if line.starts_with("  - ") {
            writeln!(
                page,
                "- {}",
                text(items.next().ok_or("unexpected constraint")?)?
            )?;
        }
    }
    if items.next().is_some() {
        return Err("use one bullet per constraint with two spaces of indentation".into());
    }

    page.push_str("\n## Out of scope\n\n");
    for item in spec["out_of_scope"]
        .as_vec()
        .ok_or("missing out_of_scope")?
    {
        writeln!(page, "- {}", text(item)?)?;
    }

    let page = page.replace('<', "&lt;").replace('>', "&gt;");
    let path = "specs/SPEC-001.md";
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--write")) {
        std::fs::write(path, page)?;
    } else if std::fs::read_to_string(path)?.replace("\r\n", "\n") != page {
        return Err("SPEC-001.md is stale. Run cargo run --example render_spec -- --write".into());
    }
    Ok(())
}
