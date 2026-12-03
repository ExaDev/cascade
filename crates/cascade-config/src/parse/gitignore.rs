//! Gitignore-style `.cascade` parser.
//!
//! Lines starting with `#` are comments. `!` negates an ignore.
//! Directives start with `:`; only `:policy` and `:target` are read here, and
//! the others the design names are an error pointing at the structured formats.
//! Conditional blocks: `:[<expr>]` opens, `:[end]` closes.

use crate::error::ConfigError;
use crate::policy::PolicyConfig;
use crate::targets::TargetConfig;
use crate::types::{CascadeConfig, IgnoreRule};

/// Parse a gitignore-style `.cascade` file.
///
/// # Errors
///
/// A `:policy` or `:target` directive whose pairs its `parse_directive`
/// refuses, or any other directive ([`ConfigError`]).
pub fn parse(content: &str) -> anyhow::Result<CascadeConfig> {
    let mut config = CascadeConfig::empty();
    let condition_stack: Vec<String> = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Conditional block open: :[<expr>]
        if let Some(expr) = trimmed.strip_prefix(":[").and_then(|s| s.strip_suffix(']')) {
            let _ = expr.trim(); // Would push to condition_stack in full impl
            continue;
        }

        // Conditional block close
        if trimmed == ":[end]" {
            continue;
        }

        // Directive
        if let Some(directive) = trimmed.strip_prefix(':') {
            parse_directive(directive.trim(), &condition_stack, &mut config)?;
            continue;
        }

        // Ignore pattern (gitignore syntax)
        let (negated, pattern) = trimmed
            .strip_prefix('!')
            .map_or((false, trimmed), |p| (true, p));

        let dir_only = pattern.ends_with('/');

        config.ignore.push(IgnoreRule {
            pattern: pattern.to_string(),
            negated,
            dir_only,
            conditions: condition_stack.clone(),
        });
    }

    Ok(config)
}

/// The `.cascade` formats that read every setting.
const STRUCTURED_FORMATS: &[&str] = &[".cascade.toml", ".cascade.yaml", ".cascade.json"];

/// Parse a directive line (after the `:` prefix).
///
/// `:policy` is parsed into [`CascadeConfig::policy`]; a repeated `:policy`
/// line overlays the earlier one key by key. Each `:target` line adds one
/// [`CascadeConfig::target`] entry. `:cache`, `:lifecycle`, `:pin`,
/// `:unpin` and `:p2p` are read only by the structured formats, so here they
/// are an error naming those formats rather than a line that silently does
/// nothing; any other directive is unknown.
fn parse_directive(
    directive: &str,
    _conditions: &[String],
    config: &mut CascadeConfig,
) -> anyhow::Result<()> {
    let (name, body) = directive
        .split_once(char::is_whitespace)
        .unwrap_or((directive, ""));
    match name {
        "policy" => {
            let policy = PolicyConfig::parse_directive(body)?;
            crate::types::overlay_policy(&mut config.policy, Some(policy));
            Ok(())
        }
        "target" => {
            config.target.push(TargetConfig::parse_directive(body)?);
            Ok(())
        }
        "cache" | "lifecycle" | "pin" | "unpin" | "p2p" => Err(ConfigError::DirectiveNotInFormat {
            directive: name.to_owned(),
            supported_in: STRUCTURED_FORMATS,
        }
        .into()),
        other => Err(ConfigError::UnknownDirective {
            directive: other.to_owned(),
        }
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every directive the design names but this format does not read is a
    /// typed error naming it and the formats that do read it, never a line
    /// silently skipped.
    #[test]
    fn unread_directives_fail_naming_the_formats_that_read_them() {
        for directive in ["cache", "lifecycle", "pin", "unpin", "p2p"] {
            let error = parse(&format!(":{directive} max_size=5GB\n")).unwrap_err();
            let typed = error.downcast_ref::<crate::ConfigError>().unwrap();
            assert_eq!(
                typed,
                &crate::ConfigError::DirectiveNotInFormat {
                    directive: directive.to_owned(),
                    supported_in: &[".cascade.toml", ".cascade.yaml", ".cascade.json"],
                }
            );
            assert!(error.to_string().contains(".cascade.toml"), "{error}");
        }
    }

    #[test]
    fn an_unknown_directive_is_an_error() {
        let error = parse(":quorum 3\n").unwrap_err();
        assert_eq!(
            error.downcast_ref::<crate::ConfigError>(),
            Some(&crate::ConfigError::UnknownDirective {
                directive: "quorum".to_owned()
            })
        );
    }

    #[test]
    fn a_conditional_block_line_is_not_a_directive() {
        let config = parse(":[device.tag == \"laptop\"]\n*.tmp\n:[end]\n").unwrap();
        assert_eq!(config.ignore.len(), 1);
    }

    #[test]
    fn parse_simple_ignores() {
        let input = "\
# Build output
target/
*.o
*.d

# Editor files
*.swp
";
        let config = parse(input).unwrap();
        assert_eq!(config.ignore.len(), 4);

        assert_eq!(config.ignore[0].pattern, "target/");
        assert!(config.ignore[0].dir_only);
        assert!(!config.ignore[0].negated);

        assert_eq!(config.ignore[1].pattern, "*.o");
        assert!(!config.ignore[1].dir_only);

        assert_eq!(config.ignore[2].pattern, "*.d");
        assert_eq!(config.ignore[3].pattern, "*.swp");
    }

    #[test]
    fn parse_negated_ignore() {
        let input = "\
*.log
!important.log
";
        let config = parse(input).unwrap();
        assert_eq!(config.ignore.len(), 2);
        assert!(!config.ignore[0].negated);
        assert!(config.ignore[1].negated);
        assert_eq!(config.ignore[1].pattern, "important.log");
    }

    #[test]
    fn parse_empty_input() {
        let config = parse("").unwrap();
        assert!(config.ignore.is_empty());
    }

    #[test]
    fn parse_comments_and_blanks() {
        let input = "\
# Comment 1

# Comment 2

";
        let config = parse(input).unwrap();
        assert!(config.ignore.is_empty());
    }
}
