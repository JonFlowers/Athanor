use std::{collections::HashSet, fmt, str::Chars};
use yaml_rust2::{
    parser::{Event, Parser},
    scanner::{ScanError, Scanner, TScalarStyle, Token, TokenType},
};

#[derive(Debug)]
pub enum Error {
    Syntax(ScanError),
    Character(usize),
    Nesting,
    Rule(&'static str),
    Unknown(String),
    Duplicate(String),
    Field(String, &'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(err) => write!(f, "YAML error: {err}"),
            Self::Character(line) => write!(f, "YAML non-printable character on line {line}"),
            Self::Nesting => f.write_str("YAML nesting limit exceeded (maximum 32 levels)"),
            Self::Rule(message) => f.write_str(message),
            Self::Unknown(key) => write!(f, "unknown field {key:?}"),
            Self::Duplicate(key) => write!(f, "duplicate key {key:?}"),
            Self::Field(key, reason) => write!(f, "{key} {reason}"),
        }
    }
}

impl std::error::Error for Error {}

type Events<'a> = Parser<Chars<'a>>;

fn next(parser: &mut Events<'_>) -> Result<Event, Error> {
    match parser.next_token() {
        Ok((event, _)) => Ok(event),
        // Scanner lookahead can hit its own limit before yielding level 33.
        Err(err) if err.info() == "recursion limit exceeded" => Err(Error::Nesting),
        Err(err) => Err(Error::Syntax(err)),
    }
}

// Check syntax and structural limits before field validation. A second pass
// avoids retaining a tree of attacker-controlled size or losing scalar styles.
fn check_structure(input: &str) -> Result<(), Error> {
    // A literal NUL can masquerade as end-of-stream in the scanner.
    if let Some(i) = input.find(|c| {
        matches!(c,
        '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f'..='\u{84}'
        | '\u{86}'..='\u{9f}' | '\u{fffe}' | '\u{ffff}')
    }) {
        let prefix = &input[..i];
        let breaks = prefix.matches(['\r', '\n']).count() - prefix.matches("\r\n").count();
        return Err(Error::Character(1 + breaks));
    }
    // The event parser consumes version directives without checking the major
    // version. Inspect only header tokens, never directive-like scalar text.
    if input.contains("%YAML") {
        for Token(mark, token) in Scanner::new(input.chars()) {
            match token {
                TokenType::VersionDirective(major, _) if major != 1 => {
                    return Err(Error::Syntax(ScanError::new(
                        mark,
                        "unsupported YAML version",
                    )));
                }
                TokenType::StreamStart(_)
                | TokenType::TagDirective(..)
                | TokenType::VersionDirective(..) => {}
                _ => break,
            }
        }
    }
    let mut parser = Parser::new_from_str(input);
    let mut depth = 0;
    let mut document = false;
    loop {
        match next(&mut parser)? {
            Event::StreamEnd if document => return Ok(()),
            Event::StreamEnd => {
                return Err(Error::Rule("empty YAML stream, expected one document"));
            }
            Event::DocumentStart if document => {
                return Err(Error::Rule("expected only one YAML document"));
            }
            Event::DocumentStart => document = true,
            Event::Alias(_) => return Err(Error::Rule("YAML aliases are forbidden")),
            Event::Scalar(_, _, anchor, tag)
            | Event::SequenceStart(anchor, tag)
            | Event::MappingStart(anchor, tag)
                if anchor != 0 || tag.is_some() =>
            {
                return Err(Error::Rule("YAML anchors and explicit tags are forbidden"));
            }
            Event::SequenceStart(..) | Event::MappingStart(..) => {
                depth += 1;
                if depth > 32 {
                    return Err(Error::Nesting);
                }
            }
            Event::MappingEnd | Event::SequenceEnd => depth -= 1,
            _ => {}
        }
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn unsigned(s: &str) -> &str {
    s.strip_prefix(['+', '-']).unwrap_or(s)
}

// YAML 1.2 Core resolves numbers by spelling, independent of machine ranges.
fn decimal(s: &str) -> bool {
    let mantissa = match s.split_once(['e', 'E']) {
        Some((base, exponent)) if digits(unsigned(exponent)) => base,
        Some(_) => return false,
        None => s,
    };
    match mantissa.split_once('.') {
        Some(("", fraction)) => digits(fraction),
        Some((whole, fraction)) => digits(whole) && (fraction.is_empty() || digits(fraction)),
        None => digits(mantissa),
    }
}

fn plain_text(s: &str) -> bool {
    if matches!(
        s,
        "" | "~"
            | "null"
            | "Null"
            | "NULL"
            | "true"
            | "True"
            | "TRUE"
            | "false"
            | "False"
            | "FALSE"
            | ".nan"
            | ".NaN"
            | ".NAN"
    ) {
        return false;
    }
    if let Some(octal) = s.strip_prefix("0o") {
        return octal.is_empty() || !octal.bytes().all(|b| matches!(b, b'0'..=b'7'));
    }
    if let Some(hex) = s.strip_prefix("0x") {
        return hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    let number = unsigned(s);
    !matches!(number, ".inf" | ".Inf" | ".INF") && !decimal(number)
}

fn text(event: Event) -> Option<String> {
    match event {
        Event::Scalar(s, style, ..) if style != TScalarStyle::Plain || plain_text(&s) => Some(s),
        _ => None,
    }
}

fn check_example(parser: &mut Events<'_>, item: Event, index: usize) -> Result<(), Error> {
    let path = format!("examples[{index}]");
    if !matches!(item, Event::MappingStart(..)) {
        return Err(Error::Field(path, "must be a mapping"));
    }

    const STEPS: [&str; 3] = ["given", "when", "then"];
    let mut seen = HashSet::new();
    loop {
        let event = next(parser)?;
        if event == Event::MappingEnd {
            break;
        }
        let key = text(event).ok_or_else(|| Error::Field(path.clone(), "keys must be strings"))?;
        let field = format!("{path}.{key}");
        if !STEPS.contains(&key.as_str()) {
            return Err(Error::Unknown(field));
        }
        if !seen.insert(key) {
            return Err(Error::Duplicate(field));
        }
        if text(next(parser)?).is_none_or(|s| s.trim().is_empty()) {
            return Err(Error::Field(field, "must be a non-blank string"));
        }
    }
    for step in STEPS {
        if !seen.contains(step) {
            return Err(Error::Field(format!("{path}.{step}"), "is required"));
        }
    }
    Ok(())
}

fn check_list(parser: &mut Events<'_>, key: &str) -> Result<(), Error> {
    if !matches!(next(parser)?, Event::SequenceStart(..)) {
        return Err(Error::Field(key.into(), "must be a list"));
    }
    let mut count = 0;
    loop {
        let item = next(parser)?;
        if item == Event::SequenceEnd {
            return if count == 0 {
                Err(Error::Field(key.into(), "must not be empty"))
            } else {
                Ok(())
            };
        }
        count += 1;
        if key == "examples" {
            check_example(parser, item, count)?;
        } else if text(item).is_none_or(|s| s.trim().is_empty()) {
            return Err(Error::Field(key.into(), "items must be non-blank strings"));
        }
    }
}

pub fn validate(input: &str) -> Result<String, Error> {
    check_structure(input)?;
    let mut parser = Parser::new_from_str(input);
    // The first pass established a stream start and one document start.
    next(&mut parser)?;
    next(&mut parser)?;
    if !matches!(next(&mut parser)?, Event::MappingStart(..)) {
        return Err(Error::Rule("YAML root must be a mapping"));
    }

    let mut seen = HashSet::new();
    let mut id = None;
    loop {
        let event = next(&mut parser)?;
        if event == Event::MappingEnd {
            break;
        }
        let key = text(event).ok_or(Error::Rule("mapping keys must be strings"))?;
        if !seen.insert(key.clone()) {
            return Err(Error::Duplicate(key));
        }
        match key.as_str() {
            "id" => {
                let value = text(next(&mut parser)?);
                if !value
                    .as_deref()
                    .and_then(|s| s.strip_prefix("SPEC-"))
                    .is_some_and(|s| s.len() == 3 && digits(s))
                {
                    return Err(Error::Field(
                        key,
                        "must be SPEC- followed by three ASCII digits",
                    ));
                }
                id = value;
            }
            "title" | "user_story" => {
                if text(next(&mut parser)?).is_none_or(|s| s.trim().is_empty()) {
                    return Err(Error::Field(key, "must be a non-blank string"));
                }
            }
            "constraints" | "out_of_scope" | "examples" => check_list(&mut parser, &key)?,
            _ => return Err(Error::Unknown(key)),
        }
    }
    for key in [
        "title",
        "user_story",
        "constraints",
        "out_of_scope",
        "examples",
    ] {
        if !seen.contains(key) {
            return Err(Error::Field(key.into(), "is required"));
        }
    }
    id.ok_or_else(|| Error::Field("id".into(), "is required"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_core_values_are_not_text() {
        for value in [
            "",
            "~",
            "NULL",
            "Null",
            "true",
            "FALSE",
            "False",
            "+01",
            "-12",
            "0o77",
            "0xAFF",
            "1.0",
            "+.5",
            "-1.e2",
            "2E-4",
            "-.Inf",
            ".NAN",
            "9999999999999999999999999999999999999999999999999999",
        ] {
            assert!(!plain_text(value), "{value:?}");
        }
    }

    #[test]
    fn similar_text_is_still_text() {
        for value in [
            "Yes",
            "OFF",
            "No",
            "nUll",
            "0o8",
            "0x",
            "+0xA",
            "1_000",
            "1e",
            "1.2.3",
            "1e+2e3",
            "１２",
            ".",
            "-.nan",
            "NaN",
            "inf",
            "2026-01-01",
        ] {
            assert!(plain_text(value), "{value:?}");
        }
    }

    #[test]
    fn decoded_keys_and_styles() {
        let valid = r#"{"\u0069d": SPEC-001, title: "NULL", user_story: List specs, constraints: [x], out_of_scope: ['1'], examples: [{given: x, when: y, then: z}]}"#;
        assert_eq!(validate(valid).unwrap(), "SPEC-001");
        assert!(matches!(
            validate(&valid.replace("title:", "id: SPEC-003, title:")),
            Err(Error::Duplicate(_))
        ));
        assert!(
            matches!(validate(&valid.replace("constraints", "π")), Err(Error::Unknown(key)) if key == "π")
        );
    }

    #[test]
    fn scanner_limit_still_reports_nesting() {
        let deep = format!("root: {}x{}", "[".repeat(999), "]".repeat(999));
        assert!(matches!(validate(&deep), Err(Error::Nesting)));
        assert!(matches!(validate("root: ["), Err(Error::Syntax(_))));
    }
}
