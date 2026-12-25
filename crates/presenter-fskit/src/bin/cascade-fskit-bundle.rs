//! Writes the application bundle that carries the file system extension.
//!
//! The bundle uses this program as the executable of the application too, since macOS wants one and the extension needs nothing from it.
#![forbid(unsafe_code)]

use std::path::Path;

use anyhow::{Context, Result};
use cascade_presenter_fskit::bundle::{BundleIdentity, write};

const USAGE: &str =
    "usage: cascade-fskit-bundle APP_IDENTIFIER GROUP_IDENTIFIER EXTENSION_EXECUTABLE OUT_DIR";

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [app, group, extension, out] = arguments.as_slice() else {
        anyhow::bail!(USAGE);
    };
    let identity = BundleIdentity::new(app, group)?;
    let host = std::env::current_exe()?;
    let bundle = write(&identity, Path::new(extension), &host, Path::new(out))
        .with_context(|| format!("cannot write a bundle to {out}"))?;
    println!("{}", bundle.app.display());
    println!("{}", bundle.extension.display());
    println!("{}", bundle.entitlements.display());
    Ok(())
}
