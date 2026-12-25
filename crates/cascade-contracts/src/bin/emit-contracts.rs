//! Prints the node's capability contracts as JSON, for the build of anything that generates code from them (the PWA's TypeScript declarations).

#![forbid(unsafe_code)]

use std::io::Write;

fn main() -> std::io::Result<()> {
    let contracts = cascade_contracts::Contracts::embedded();
    writeln!(std::io::stdout().lock(), "{}", contracts.to_json())
}
