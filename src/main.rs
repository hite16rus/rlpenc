//! Command line front end for the RLP encoder.
//!
//! Reads a comma separated token list, encodes it as an RLP list and prints
//! the result as hex. The `--single` flag encodes the joined tokens as one
//! byte string instead.

mod parse;
mod rlp;

use std::io::Write;
use std::process::ExitCode;

use parse::parse_input;
use rlp::{encode_bytes, encode_list, to_hex};

const USAGE: &str = "\
rlpenc - encode byte strings into RLP and print hex

usage:
  rlpenc <tokens> [--single]

arguments:
  <tokens>       comma separated values, hex (0x01) or literal text (cat)

options:
  --single       encode the joined tokens as one byte string
  -h, --help     print this text
  -V, --version  print the version
";

/// What the argument parser decided to do.
enum Command {
    Help,
    Version,
    Encode(Options),
}

/// Everything needed for one encoding run.
struct Options {
    tokens: String,
    single: bool,
}

/// Turns the raw argument list into a command.
fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut tokens: Option<String> = None;
    let mut single = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--single" => single = true,
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown flag: {}", other));
            }
            other => {
                if tokens.is_some() {
                    return Err("expected one token argument".to_string());
                }
                tokens = Some(other.to_string());
            }
        }
    }
    match tokens {
        Some(tokens) => Ok(Command::Encode(Options { tokens, single })),
        None => Err("missing token argument".to_string()),
    }
}

/// Encodes the tokens, writes one hex line and returns the exit code.
fn run(args: &[String], out: &mut dyn Write) -> i32 {
    match parse_args(args) {
        Ok(Command::Help) => {
            let _ = out.write_all(USAGE.as_bytes());
            0
        }
        Ok(Command::Version) => {
            let _ = writeln!(out, "rlpenc {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Ok(Command::Encode(options)) => {
            let items = match parse_input(&options.tokens) {
                Ok(items) => items,
                Err(err) => {
                    let _ = writeln!(out, "error: {}", err);
                    return 2;
                }
            };
            let encoded = if options.single {
                let mut joined = Vec::new();
                for item in &items {
                    joined.extend_from_slice(item);
                }
                encode_bytes(&joined)
            } else {
                let encoded_items: Vec<Vec<u8>> =
                    items.iter().map(|item| encode_bytes(item)).collect();
                encode_list(&encoded_items)
            };
            let _ = writeln!(out, "{}", to_hex(&encoded));
            0
        }
        Err(message) => {
            let _ = writeln!(out, "error: {}\n\n{}", message, USAGE);
            2
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = std::io::stdout();
    let code = run(&args, &mut stdout);
    ExitCode::from(code as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(args: &[&str]) -> String {
        let owned: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let mut buffer: Vec<u8> = Vec::new();
        let code = run(&owned, &mut buffer);
        assert_eq!(code, 0, "expected success for {:?}", args);
        String::from_utf8(buffer).expect("utf8 output")
    }

    #[test]
    fn three_bytes_become_a_list() {
        assert_eq!(encode(&["0x01,0x02,0x03"]), "0xc3010203\n");
    }

    #[test]
    fn text_tokens_are_encoded_too() {
        assert_eq!(encode(&["cat,dog"]), "0xc88363617483646f67\n");
    }

    #[test]
    fn single_flag_joins_tokens() {
        assert_eq!(encode(&["--single", "0xde,0xad"]), "0x82dead\n");
    }

    #[test]
    fn empty_hex_token_is_empty_string() {
        assert_eq!(encode(&["0x"]), "0xc180\n");
    }

    #[test]
    fn bad_hex_exits_two() {
        let args = vec!["0xabc".to_string()];
        let mut buffer = Vec::new();
        assert_eq!(run(&args, &mut buffer), 2);
    }

    #[test]
    fn unknown_flag_exits_two() {
        let args = vec!["--nope".to_string()];
        let mut buffer = Vec::new();
        assert_eq!(run(&args, &mut buffer), 2);
    }

    #[test]
    fn help_exits_zero() {
        let args = vec!["--help".to_string()];
        let mut buffer = Vec::new();
        assert_eq!(run(&args, &mut buffer), 0);
        assert!(String::from_utf8(buffer).unwrap().contains("usage:"));
    }
}
