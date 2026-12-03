//! Typed `.cascade` parse errors callers can match on.

/// A `.cascade` file that cannot be read as written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// A gitignore-style `.cascade` file uses a directive the design defines
    /// but this format does not read; the setting must go in one of
    /// `supported_in` instead.
    #[error(
        "the `:{directive}` directive is not read from a gitignore-style .cascade file; put it in {}",
        supported_in.join(", ")
    )]
    DirectiveNotInFormat {
        /// The directive, without its leading `:`.
        directive: String,
        /// The `.cascade` file formats that read this setting.
        supported_in: &'static [&'static str],
    },
    /// A gitignore-style `.cascade` file uses a directive no format defines.
    #[error("unknown .cascade directive `:{directive}`")]
    UnknownDirective {
        /// The directive, without its leading `:`.
        directive: String,
    },
}
