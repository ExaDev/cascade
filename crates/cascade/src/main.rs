#![forbid(unsafe_code)]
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

// The daemon allocates and frees per-file state across many threads, and glibc keeps much of the freed memory in its per-thread arenas: on a store of hundreds of thousands of files that was about half of the resident set. mimalloc returns freed pages to the system.
#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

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
    if let Some((device_id, token, call)) = remote_call(&derived, &matches)? {
        let token_json = token
            .as_deref()
            .map(cli::remote::read_token_file)
            .transpose()?;
        let code = rt.block_on(cli::remote::call(
            &ctx, &device_id, token_json, &derived, &call,
        ))?;
        std::process::exit(code);
    }
    let args = cli::Cli::from_arg_matches(&matches)?;
    // These open the peer-to-peer backend for one command. Its LAN discovery listens on a thread that cannot be interrupted, and the command does not wait for that to end. Everything else is waited for, since the daemon may still be writing.
    let one_command = matches!(
        args.command,
        cli::Commands::Remote { .. } | cli::Commands::Store { .. }
    );
    let result = rt.block_on(args.run(&ctx));
    if one_command {
        rt.shutdown_background();
    }
    result
}

/// The peer, the token file and the capability call of `remote <device> call <command>`, when that is the command line.
fn remote_call(
    derived: &herald_cli::Derived,
    matches: &clap::ArgMatches,
) -> Result<Option<(String, Option<std::path::PathBuf>, herald_cli::Invocation)>> {
    let Some(remote) = matches.subcommand_matches("remote") else {
        return Ok(None);
    };
    let Some(call) = remote.subcommand_matches("call") else {
        return Ok(None);
    };
    let Some(invocation) = derived.invocation(call)? else {
        return Ok(None);
    };
    let device_id = remote
        .get_one::<String>("device_id")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("remote requires a device id"))?;
    Ok(Some((
        device_id,
        remote.get_one::<std::path::PathBuf>("token").cloned(),
        invocation,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(
        args: &[&str],
    ) -> Option<(String, Option<std::path::PathBuf>, herald_cli::Invocation)> {
        let derived = cli::capabilities::derived().unwrap();
        let matches = cli::command(&derived)
            .try_get_matches_from(std::iter::once("cascade").chain(args.iter().copied()))
            .unwrap();
        remote_call(&derived, &matches).unwrap()
    }

    #[test]
    fn a_capability_is_called_on_a_peer_as_it_is_called_here() {
        let (device, token, call) = parse(&[
            "remote",
            "PEER",
            "--token",
            "grant.json",
            "call",
            "pin-list",
            "--json",
        ])
        .expect("a remote call");
        assert_eq!(device, "PEER");
        assert_eq!(token, Some(std::path::PathBuf::from("grant.json")));
        assert_eq!(call.capability.name.as_str(), "pin.list");
        assert!(call.json);
    }

    #[test]
    fn the_peer_commands_that_are_not_calls_are_left_to_the_remote_command() {
        assert!(parse(&["remote", "PEER", "status"]).is_none());
    }
}
