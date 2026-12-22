//! The command line reference, generated from the command tree so it cannot drift from the commands.
//!
//! `docs/cli-reference.md` is the rendering of [`render`], and a test fails when the two differ. Run the test with `UPDATE_CLI_REFERENCE=1` to rewrite the document after changing a command.
//!
//! Commands that exist only in some builds (those behind the `mcp` feature) are left out, so the reference is the same on every build; `cascade mcp` is documented in the text around the generated part.

use clap::{Arg, Command};
use std::fmt::Write as _;

/// The command that carries a second copy of every capability command, which the reference lists once, at the top level.
const REPEATS_THE_CAPABILITY_COMMANDS: &str = "cascade remote call";

/// Commands that are only in a build with a feature on.
const FEATURE_GATED: &[&str] = &["mcp"];

fn visible(command: &Command) -> impl Iterator<Item = &Command> {
    command
        .get_subcommands()
        .filter(|sub| sub.get_name() != "help" && !sub.is_hide_set())
        .filter(|sub| !FEATURE_GATED.contains(&sub.get_name()))
}

/// How an argument is written on a command line.
fn spelling(arg: &Arg) -> String {
    let value = arg
        .get_value_names()
        .and_then(|names| names.first())
        .map_or_else(|| arg.get_id().as_str().to_uppercase(), ToString::to_string);
    match (arg.get_long(), arg.get_short(), arg.is_positional()) {
        (_, _, true) => format!("<{value}>"),
        (Some(long), Some(short), false) if arg.get_action().takes_values() => {
            format!("-{short}, --{long} <{value}>")
        }
        (Some(long), None, false) if arg.get_action().takes_values() => {
            format!("--{long} <{value}>")
        }
        (Some(long), Some(short), false) => format!("-{short}, --{long}"),
        (Some(long), None, false) => format!("--{long}"),
        (None, Some(short), false) => format!("-{short}"),
        (None, None, false) => arg.get_id().to_string(),
    }
}

fn describe(text: Option<&clap::builder::StyledStr>) -> String {
    text.map(|text| text.to_string().replace('\n', " ").replace('|', "\\|"))
        .unwrap_or_default()
}

fn table(command: &Command, out: &mut String) {
    let args: Vec<&Arg> = command
        .get_arguments()
        .filter(|arg| !matches!(arg.get_id().as_str(), "help" | "version"))
        .collect();
    if args.is_empty() {
        return;
    }
    out.push_str("| Argument | Required | Description |\n| --- | --- | --- |\n");
    for arg in args {
        let default = arg.get_default_values();
        let mut about = describe(arg.get_long_help().or_else(|| arg.get_help()))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(first) = default.first() {
            write!(about, " Default: `{}`.", first.to_string_lossy())
                .expect("a string accepts writes");
        }
        // A flag's `true` and `false` are not choices a person makes.
        let values = arg.get_possible_values();
        let names: Vec<String> = values
            .iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| format!("`{}`", value.get_name()))
            .collect();
        if arg.get_action().takes_values() && !names.is_empty() && names != ["`true`", "`false`"] {
            write!(about, " One of {}.", names.join(", ")).expect("a string accepts writes");
        }
        writeln!(
            out,
            "| `{}` | {} | {} |",
            spelling(arg),
            if arg.is_required_set() { "yes" } else { "no" },
            about.trim()
        )
        .expect("a string accepts writes");
    }
    out.push('\n');
}

fn section(command: &Command, path: &mut Vec<String>, out: &mut String) {
    let heading = path.join(" ");
    let depth = path.len().min(4) + 1;
    writeln!(out, "{} `{heading}`\n", "#".repeat(depth)).expect("a string accepts writes");
    if let Some(about) = command.get_long_about().or_else(|| command.get_about()) {
        writeln!(out, "{}\n", about.to_string().trim()).expect("a string accepts writes");
    }
    let mut usage = command.clone().bin_name(heading.clone());
    let usage = usage.render_usage().to_string();
    writeln!(
        out,
        "```\n{}\n```\n",
        usage.trim_start_matches("Usage: ").trim()
    )
    .expect("a string accepts writes");
    table(command, out);
    // `remote <device> call` mounts every capability command again, so listing them there would repeat the whole reference.
    if heading == REPEATS_THE_CAPABILITY_COMMANDS {
        return;
    }
    for sub in visible(command) {
        path.push(sub.get_name().to_owned());
        section(sub, path, out);
        path.pop();
    }
}

/// The reference for the command tree `root`, as Markdown.
#[must_use]
pub fn render(root: &Command) -> String {
    let mut out = String::new();
    out.push_str("<!-- Generated from the command tree by `cargo test -p cascade cli::reference`. Do not edit: change a command, then run the test with UPDATE_CLI_REFERENCE=1. -->\n\n");
    out.push_str("# Command line reference\n\n");
    if let Some(about) = root.get_about() {
        writeln!(out, "{about}\n").expect("a string accepts writes");
    }
    out.push_str("## Global options\n\n");
    table(root, &mut out);
    out.push_str("## Commands\n\n");
    for command in visible(root) {
        let mut path = vec![root.get_name().to_owned(), command.get_name().to_owned()];
        section(command, &mut path, &mut out);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn document() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli-reference.md")
    }

    #[test]
    fn the_reference_document_is_the_command_tree_rendered() {
        let derived = super::super::capabilities::derived().unwrap();
        let rendered = render(&super::super::command(&derived));
        if std::env::var_os("UPDATE_CLI_REFERENCE").is_some() {
            std::fs::write(document(), &rendered).unwrap();
        }
        // A Windows checkout may have converted the line endings.
        let on_disk = std::fs::read_to_string(document())
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert!(
            on_disk == rendered,
            "docs/cli-reference.md is out of date: run `UPDATE_CLI_REFERENCE=1 cargo test -p cascade cli::reference` and commit the result"
        );
    }

    #[test]
    fn every_command_is_in_the_reference() {
        let derived = super::super::capabilities::derived().unwrap();
        let rendered = render(&super::super::command(&derived));
        for heading in [
            "`cascade pin-list`",
            "`cascade status`",
            "`cascade adopt plan`",
            "`cascade cache evict`",
            "`cascade grant add`",
        ] {
            assert!(
                rendered.contains(heading),
                "{heading} is not in the reference"
            );
        }
        assert!(!rendered.contains("`cascade mcp`"));
    }
}
