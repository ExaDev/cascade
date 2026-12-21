#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
mod cli;

use anyhow::Result;
use clap::FromArgMatches as _;

fn main() -> Result<()> {
    // The capability commands are derived from the registry, so the command line is built from them as well as from the commands defined in `cli`.
    let derived = cli::capabilities::derived()?;
    let matches = cli::command(&derived).get_matches();
    let global = cli::GlobalArgs::from_arg_matches(&matches)?;
    let ctx = cli::CliContext::resolve(&global.config)?;

    // Derive the tracing filter from --quiet / --verbose, unless RUST_LOG is set.
    let filter = if global.quiet {
        tracing_subscriber::EnvFilter::new("warn")
    } else {
        let level = match global.verbose {
            0 => "info",
            1 => "debug",
            _ => "trace",
        };
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(level))
    };

    // Logs go to stderr: stdout is the command's result, and for `cascade mcp` the protocol.
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let rt = tokio::runtime::Runtime::new()?;
    if let Some(call) = derived.invocation(&matches)? {
        let code = rt.block_on(cli::capabilities::run(&ctx, &derived, &call))?;
        std::process::exit(code);
    }
    let args = cli::Cli::from_arg_matches(&matches)?;
    rt.block_on(args.run(&ctx))
}
