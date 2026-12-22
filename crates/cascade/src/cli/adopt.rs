//! `cascade adopt`: bring an existing directory under Cascade without changing it.
//!
//! `adopt plan` reads a directory's entries and file sizes, applies the exclusions adoption would apply and reports what would be indexed. It never opens a file's content and never writes, so it is safe to run on a tree that other tools are using.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cascade_backend_local::manifest::{WalkEvent, walk_visit};
use cascade_backend_local::preset::Preset;
use cascade_capabilities::adopt::presets;
use clap::Subcommand;

/// What `cascade adopt` can do.
#[derive(Debug, Subcommand)]
pub enum AdoptCommand {
    /// Print a manifest of a directory's files (path, size, SHA-256, modification time in nanoseconds), one tab-separated line each
    ///
    /// The walk and the exclusions are the ones `adopt run` uses, so the manifest lists exactly the files an adoption would offer. Nothing is written but standard output; a file that cannot be read or whose name holds a tab or a newline is reported on standard error and makes the exit status non-zero after every other line has been printed.
    Manifest {
        /// The directory to list
        dir: PathBuf,

        /// List the directories a build or a package manager recreates instead of leaving them out; credential files are always left out
        #[arg(long)]
        keep_regenerable: bool,
    },
}

/// Run an `adopt` subcommand.
///
/// # Errors
///
/// Returns an error when the directory cannot be read, the endpoint is not a usable URL, or any file could not be adopted (after reporting every outcome).
pub fn run(command: &AdoptCommand) -> Result<()> {
    match command {
        AdoptCommand::Manifest {
            dir,
            keep_regenerable,
        } => {
            let root = dir
                .canonicalize()
                .with_context(|| format!("cannot read {}", dir.display()))?;
            let stdout = std::io::stdout();
            let failures = write_manifest(
                &root,
                &presets(*keep_regenerable),
                &mut std::io::BufWriter::new(stdout.lock()),
                &mut std::io::stderr(),
            )?;
            if failures == 0 {
                Ok(())
            } else {
                anyhow::bail!("{failures} entries could not be listed")
            }
        }
    }
}

/// Write the manifest of `root` to `out` and each problem to `problems`, returning how many problems there were.
///
/// A line is `path`, `size`, `sha256` and `mtime_ns`, tab-separated, in walk order. Content is hashed as it is read, in chunks, so memory does not grow with the tree.
///
/// # Errors
///
/// Returns an error when `root` cannot be walked or `out` cannot be written.
pub fn write_manifest(
    root: &Path,
    presets: &[Preset],
    out: &mut dyn std::io::Write,
    problems: &mut dyn std::io::Write,
) -> Result<u64> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let mut failures = 0_u64;
    let mut write_error: Option<std::io::Error> = None;
    walk_visit(root, presets, &mut |event| {
        let mut problem = |text: String| {
            failures += 1;
            if let Err(error) = writeln!(problems, "{text}") {
                write_error.get_or_insert(error);
            }
        };
        match event {
            WalkEvent::Unreadable(reason) => problem(format!("unreadable: {reason}")),
            WalkEvent::File { relative, .. } if relative.contains(['\t', '\n']) => {
                problem(format!("name holds a tab or newline: {relative:?}"));
            }
            WalkEvent::File { relative, .. } => {
                let path = root.join(&relative);
                let listed = (|| -> std::io::Result<String> {
                    let mut file = std::fs::File::open(&path)?;
                    let mtime = file
                        .metadata()?
                        .modified()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_nanos());
                    let mut hasher = Sha256::new();
                    let mut size = 0_u64;
                    let mut chunk = vec![0_u8; 1 << 20];
                    loop {
                        let read = file.read(&mut chunk)?;
                        if read == 0 {
                            break;
                        }
                        size += read as u64;
                        hasher.update(chunk.get(..read).unwrap_or_default());
                    }
                    Ok(format!(
                        "{relative}\t{size}\t{}\t{mtime}",
                        data_encoding::HEXLOWER.encode(&hasher.finalize())
                    ))
                })();
                match listed {
                    Ok(line) => {
                        if let Err(error) = writeln!(out, "{line}") {
                            write_error.get_or_insert(error);
                        }
                    }
                    Err(error) => problem(format!("{relative}: {error}")),
                }
            }
            WalkEvent::SkippedDir | WalkEvent::SkippedFile | WalkEvent::Symlink => {}
        }
    })?;
    if let Some(error) = write_error {
        return Err(error.into());
    }
    out.flush()?;
    Ok(failures)
}

#[cfg(test)]
#[path = "adopt_tests.rs"]
mod tests;
