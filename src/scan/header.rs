use super::{Artefact, Diagnostic, Mode, model};
use crate::{LIMIT, yaml};
use std::io::{self, BufRead, BufReader, Read};
use yaml_rust2::{
    Yaml, YamlLoader,
    parser::{Event, MarkedEventReceiver, Parser},
    scanner::TScalarStyle,
};

pub(super) enum Header {
    Complete(Vec<u8>),
    Invalid,
}

fn marker(line: &[u8]) -> bool {
    let Some(rest) = line.strip_prefix(b"athanor:") else {
        return false;
    };
    rest.is_empty() || rest[0].is_ascii_whitespace()
}

pub(super) fn read(input: impl Read) -> io::Result<Option<Header>> {
    // The longest opening delimiter includes a three-byte BOM and CRLF.
    let mut reader = BufReader::new(input);
    let mut bytes = Vec::new();
    reader.by_ref().take(8).read_until(b'\n', &mut bytes)?;
    let first = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    if !matches!(first, b"---\n" | b"---\r\n") {
        return Ok(None);
    }
    bytes.clear();
    // Count raw header bytes, with room for one closing delimiter.
    let mut bounded = reader.take(LIMIT + 5);
    let mut opted_in = false;
    loop {
        let start = bytes.len();
        let count = bounded.read_until(b'\n', &mut bytes)?;
        let line = &bytes[start..];
        if matches!(line, b"---\n" | b"---\r\n" | b"---") {
            bytes.truncate(start);
            return Ok(opted_in.then_some(Header::Complete(bytes)));
        }
        opted_in |= marker(line);
        if count == 0 || bytes.len() as u64 > LIMIT {
            return Ok(opted_in.then_some(Header::Invalid));
        }
    }
}

// The loader clones aliased subtrees. Track their expanded size before
// handing events to it, so a small header cannot trigger exponential growth.
fn load(text: &str) -> Option<YamlLoader> {
    const MAX_DEPTH: usize = 128;
    const MAX_EXPANDED_SIZE: usize = 4 * LIMIT as usize;
    yaml::check_characters(text).ok()?;
    let mut parser = Parser::new_from_str(text);
    let mut loader = YamlLoader::default();
    let mut anchors = std::collections::HashMap::new();
    let mut stack = Vec::new();
    let mut size = 0usize;
    let mut documents = 0;
    loop {
        let (mut event, mark) = parser.next_token().ok()?;
        match &mut event {
            Event::StreamEnd => break,
            Event::DocumentStart => {
                documents += 1;
                if documents > 1 {
                    return None;
                }
            }
            Event::MappingStart(id, _) | Event::SequenceStart(id, _) => {
                if stack.len() >= MAX_DEPTH {
                    return None;
                }
                stack.push((*id, size, 1usize));
                size += 1;
            }
            Event::MappingEnd | Event::SequenceEnd => {
                let (id, start, depth) = stack.pop()?;
                if let Some((_, _, parent)) = stack.last_mut() {
                    *parent = (*parent).max(depth + 1);
                }
                if id != 0 {
                    anchors.insert(id, (size - start, depth));
                }
            }
            Event::Alias(id) => {
                let &(cost, depth) = anchors.get(id)?;
                if stack.len() + depth > MAX_DEPTH {
                    return None;
                }
                if let Some((_, _, parent)) = stack.last_mut() {
                    *parent = (*parent).max(depth + 1);
                }
                size += cost;
            }
            Event::Scalar(value, style, id, tag) => {
                let cost = value.len() + 1;
                size += cost;
                if *id != 0 {
                    anchors.insert(*id, (cost, 0));
                }
                // Preserve quoted values. yaml-rust2 otherwise reads plain
                // Null and NULL as strings and some text as floating point.
                if let Some(explicit) = tag {
                    // Explicit core types take precedence over quotation.
                    if explicit.handle == "tag:yaml.org,2002:" {
                        *style = TScalarStyle::Plain;
                    }
                } else if *style == TScalarStyle::Plain {
                    if yaml::plain_text(value) {
                        *style = TScalarStyle::DoubleQuoted;
                    } else if matches!(Yaml::from_str(value), Yaml::String(_)) {
                        // Core null spellings and out-of-range integers must
                        // never become strings just because the loader cannot
                        // represent them. Keep them non-textual for validation.
                        *value = "null".into();
                    }
                }
            }
            _ => {}
        }
        if size > MAX_EXPANDED_SIZE {
            return None;
        }
        loader.on_event(event, mark);
    }
    // A duplicate mapping key prevents the loader completing the document.
    (loader.documents().len() == 1).then_some(loader)
}

pub(super) fn parse(header: &Header, path: &str, mode: Mode) -> Result<Artefact, Diagnostic> {
    let problem = |code, message: String| Diagnostic {
        path: path.to_owned(),
        code,
        message,
    };
    let invalid = || {
        problem(
            "invalid_header",
            "Invalid, oversized or unterminated YAML header".into(),
        )
    };
    let Header::Complete(bytes) = header else {
        return Err(invalid());
    };
    let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
    let loader = load(text).ok_or_else(invalid)?;
    let data = &loader.documents()[0]["athanor"];
    let fields = data
        .as_hash()
        .ok_or_else(|| problem("invalid_header", "athanor must be a mapping".into()))?;
    match data["version"] {
        Yaml::Integer(1) => {}
        Yaml::Integer(_) => {
            return Err(problem("unsupported_version", "Expected version 1".into()));
        }
        _ => {
            return Err(problem(
                "invalid_field",
                "version must be an integer".into(),
            ));
        }
    }
    let field = |key: &str| {
        data[key]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| problem("invalid_field", format!("{key} must be a non-blank string")))
    };
    Ok(Artefact {
        id: field("id")?,
        kind: field("type")?,
        title: field("title")?,
        status: if !fields.contains_key(&Yaml::String("status".into())) {
            None
        } else {
            Some(field("status")?)
        },
        path: path.to_owned(),
        github: if matches!(mode, Mode::Project) {
            fields.get(&Yaml::String("github".into())).cloned()
        } else {
            None
        },
        agents: if matches!(mode, Mode::Project) {
            fields.get(&Yaml::String("agents".into())).cloned()
        } else {
            None
        },
        links: match mode {
            Mode::Scan => Vec::new(),
            Mode::Model | Mode::Project => model::links(fields),
        },
    })
}
