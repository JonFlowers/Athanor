#![forbid(unsafe_code)]

mod agents;
mod checkout;
mod delivery;
mod scan;
mod serve;
mod yaml;

use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

const LIMIT: u64 = 1_048_576;

fn read_input(path: &Path) -> io::Result<String> {
    // Check before opening so that a named pipe cannot block a local invocation.
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }

    // One extra byte distinguishes an exact fit from a truncated document.
    let mut bytes = Vec::new();
    File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file exceeds 1 MiB limit",
        ));
    }
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8"))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let path = match args.as_slice() {
        [command, rest @ ..] if command == "serve" => return serve::run(rest),
        [command, root] if command == "scan" && !root.is_empty() => {
            return scan::run(Path::new(root), scan::Mode::Scan);
        }
        [command, root] if command == "model" && !root.is_empty() => {
            return scan::run(Path::new(root), scan::Mode::Model);
        }
        [command, ..] if command == "model" => {
            let _ = writeln!(io::stderr(), "Usage: athanor model <root>");
            return ExitCode::from(2);
        }
        [command, ..] if command == "scan" => {
            let _ = writeln!(io::stderr(), "Usage: athanor scan <root>");
            return ExitCode::from(2);
        }
        [command, action, name]
            if command == "spec" && action == "validate" && !name.is_empty() =>
        {
            Path::new(name)
        }
        _ => {
            let _ = writeln!(io::stderr(), "Usage: athanor spec validate <path>");
            return ExitCode::from(2);
        }
    };

    let input = match read_input(path) {
        Ok(input) => input,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let document = input.strip_prefix('\u{feff}').unwrap_or(&input);
    match yaml::validate(document) {
        Ok(id) => match writeln!(io::stdout(), "Valid {id}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                let _ = writeln!(io::stderr(), "Cannot write result: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}
