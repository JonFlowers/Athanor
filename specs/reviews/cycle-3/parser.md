# Cycle 3 · yaml-rust2 0.13.2 compatibility probe

**Keep dependency selection open.** For [SPEC-001 r2](../SPEC-001-r2.md), the high-level loader loses a required distinction. Plain NULL and quoted "NULL" both became strings. Events retain the styles. Require independent A2 rejection of plain NULL and A1 success for quoted "NULL" in otherwise valid files. Verify full YAML Core scalar resolution before adoption.

The loader rejected a duplicate decoded key with different quoting. The event stream delivered both keys, so an event consumer must track decoded keys per mapping. A4 should assert the key and reason.

Depth 32 completed and the probe stopped at the 33rd collection start. At depth 1,000 the scanner returned an error after just two observed collection starts. Event counting cannot guarantee a bound on scanner lookahead. Handle scanner errors as input errors with YAML location and cause, and test deep input under resource limits. An earlier exploratory run panicked when the probe unwrapped this scanner error. The final probe explicitly captures it. No library panic was observed.

## Reproduction

Used an empty temporary directory under /tmp, rustc 1.100.1 and Cargo 1.100.1. Save the following files there, then run `export CARGO_HOME="$PWD/home"`, `cargo fetch` and `cargo run --offline --locked --quiet`. Final exit 0 means the probe completed. No application, CLI acceptance test or exhaustive Core conformance test ran. The fixed scalar examples use unwrap only in the disposable probe. No repository dependencies changed.

The downloaded crate SHA-256 was `4a8af4469040402b7fe43c26575bab9a3069f0717c4a2931ecf4fb8728ee4cec`. Generated Cargo.lock SHA-256 was `f074361df2e7cfc036e151bf1e3ed591c59918ddcfae9f2271d09750feaf2adf`. A new fetch may resolve different transitive versions.

### Cargo.toml

```toml
[package]
name="probe"
version="0.0.0"
edition="2021"
[dependencies]
yaml-rust2="=0.13.2"
```

### src/main.rs

```rust
#![forbid(unsafe_code)]
use yaml_rust2::{parser::{Event, Parser}, YamlLoader};
fn main() {
    for s in ["title: NULL", "title: \"NULL\"", "title: a\n\"title\": b"] {
        println!("{s:?} -> {:?}", YamlLoader::load_from_str(s));
        let mut parser = Parser::new_from_str(s);
        loop {
            match parser.next_token().unwrap().0 {
                Event::Scalar(value, style, ..) => println!("  {value:?} {style:?}"),
                Event::StreamEnd => break,
                _ => {}
            }
        }
    }
    for n in [32, 33, 1000] {
        let s = format!("root: {}x{}", "[".repeat(n-1), "]".repeat(n-1));
        let mut parser = Parser::new_from_str(&s);
        let (mut depth, mut peak) = (0, 0);
        loop {
            let event = match parser.next_token() {
                Ok((event, _)) => event,
                Err(err) => { println!("depth {n}: peak {peak}, {err}"); break; }
            };
            match event {
                Event::MappingStart(..) | Event::SequenceStart(..) => {
                    depth += 1;
                    peak = peak.max(depth);
                    if depth == 33 {
                        println!("depth {n}: stopped at {depth}");
                        break;
                    }
                }
                Event::MappingEnd | Event::SequenceEnd => depth -= 1,
                Event::StreamEnd => {
                    println!("depth {n}: peak {peak}, final {depth}");
                    break;
                }
                _ => {}
            }
        }
    }
}
```

### Observed stdout

```text
"title: NULL" -> Ok([Hash({String("title"): String("NULL")})])
  "title" Plain
  "NULL" Plain
"title: \"NULL\"" -> Ok([Hash({String("title"): String("NULL")})])
  "title" Plain
  "NULL" DoubleQuoted
"title: a\n\"title\": b" -> Err(ScanError { mark: Marker { index: 18, line: 2, col: 9 }, info: "String(\"title\"): duplicated key in mapping" })
  "title" Plain
  "a" Plain
  "title" DoubleQuoted
  "b" Plain
depth 32: peak 32, final 0
depth 33: stopped at 33
depth 1000: peak 2, recursion limit exceeded at byte 261 line 1 column 262
```
