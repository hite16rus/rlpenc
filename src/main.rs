//! Command line front end for the RLP encoder.

const USAGE: &str = "rlpenc - encode byte strings into RLP and print hex\n\nusage:\n  rlpenc <tokens> [--single]\n";

fn main() {
    print!("{}", USAGE);
}
