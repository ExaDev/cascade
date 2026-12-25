//! The application bundle that carries the file system extension.
//!
//! macOS runs a file system extension only from a signed application bundle, so what the bundle declares is written here and there is no other source for it.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::location::SCHEME;

/// The Objective-C name of the class that `FSKit` starts the extension with.
pub const PRINCIPAL_CLASS: &str = "CascadeFileSystem";

/// The key, in the information property list of the extension, of the group whose container holds the presentations.
pub const GROUP_KEY: &str = "CascadePresentationGroup";

/// The name that `mount -t` takes.
pub const SHORT_NAME: &str = "cascade";

const EXTENSION_NAME: &str = "CascadeFileSystem";
const HOST_NAME: &str = "Cascade";

/// The identifiers that the signer of a bundle chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleIdentity {
    app: String,
    group: String,
}

impl BundleIdentity {
    /// Identify the application as `app`, and the application group that it shares files through as `group`.
    ///
    /// # Errors
    /// Fails when either is not made of letters, digits, dots and hyphens.
    pub fn new(app: &str, group: &str) -> io::Result<Self> {
        for identifier in [app, group] {
            let valid = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-');
            if identifier.is_empty() || !identifier.bytes().all(valid) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{identifier:?} is not an identifier"),
                ));
            }
        }
        Ok(Self {
            app: app.to_owned(),
            group: group.to_owned(),
        })
    }
}

/// A value of a property list. The text of one never needs escaping, because [`BundleIdentity`] refuses what would and everything else is a constant.
enum Value<'a> {
    Text(&'a str),
    Flag(bool),
    List(Vec<Self>),
    Table(Vec<(&'a str, Self)>),
}

impl Value<'_> {
    fn write(&self, to: &mut String) {
        // Writing to a string cannot fail.
        let _ = match self {
            Self::Text(text) => write!(to, "<string>{text}</string>"),
            Self::Flag(flag) => write!(to, "<{flag}/>"),
            Self::List(values) => {
                to.push_str("<array>");
                for value in values {
                    value.write(to);
                }
                write!(to, "</array>")
            }
            Self::Table(entries) => {
                to.push_str("<dict>");
                for (key, value) in entries {
                    let _ = write!(to, "<key>{key}</key>");
                    value.write(to);
                }
                write!(to, "</dict>")
            }
        };
    }

    fn document(&self) -> String {
        let mut text = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">",
        );
        self.write(&mut text);
        text.push_str("</plist>\n");
        text
    }
}

fn bundle_keys<'a>(
    identifier: &'a str,
    name: &'a str,
    package: &'a str,
) -> Vec<(&'a str, Value<'a>)> {
    vec![
        ("CFBundleIdentifier", Value::Text(identifier)),
        ("CFBundleExecutable", Value::Text(name)),
        ("CFBundleName", Value::Text(name)),
        ("CFBundlePackageType", Value::Text(package)),
        ("CFBundleInfoDictionaryVersion", Value::Text("6.0")),
        ("CFBundleVersion", Value::Text(env!("CARGO_PKG_VERSION"))),
        (
            "CFBundleShortVersionString",
            Value::Text(env!("CARGO_PKG_VERSION")),
        ),
        ("LSMinimumSystemVersion", Value::Text("26.0")),
    ]
}

/// The information property list of the extension.
#[must_use]
pub fn extension_info(identity: &BundleIdentity) -> String {
    let identifier = format!("{}.filesystem", identity.app);
    let options = || Value::Table(vec![("shortOptions", Value::Text("o:"))]);
    let mut entries = bundle_keys(&identifier, EXTENSION_NAME, "XPC!");
    entries.push((GROUP_KEY, Value::Text(&identity.group)));
    entries.push((
        "EXAppExtensionAttributes",
        Value::Table(vec![
            (
                "EXExtensionPointIdentifier",
                Value::Text("com.apple.fskit.fsmodule"),
            ),
            ("EXExtensionPrincipalClass", Value::Text(PRINCIPAL_CLASS)),
            ("FSShortName", Value::Text(SHORT_NAME)),
            ("FSSupportedSchemes", Value::List(vec![Value::Text(SCHEME)])),
            ("FSSupportsGenericURLResources", Value::Flag(true)),
            ("FSSupportsBlockResources", Value::Flag(false)),
            ("FSSupportsPathURLs", Value::Flag(false)),
            ("FSSupportsServerURLs", Value::Flag(false)),
            (
                "FSRequiresSecurityScopedPathURLResources",
                Value::Flag(false),
            ),
            ("FSActivateOptionSyntax", options()),
            ("FSMediaTypes", Value::Table(Vec::new())),
            ("FSPersonalities", Value::Table(Vec::new())),
        ]),
    ));
    Value::Table(entries).document()
}

/// The information property list of the application around the extension.
#[must_use]
pub fn host_info(identity: &BundleIdentity) -> String {
    let mut entries = bundle_keys(&identity.app, HOST_NAME, "APPL");
    entries.push(("LSUIElement", Value::Flag(true)));
    Value::Table(entries).document()
}

/// What the signature of the extension must entitle it to.
#[must_use]
pub fn extension_entitlements(identity: &BundleIdentity) -> String {
    Value::Table(vec![
        ("com.apple.developer.fskit.fsmodule", Value::Flag(true)),
        ("com.apple.security.app-sandbox", Value::Flag(true)),
        (
            "com.apple.security.application-groups",
            Value::List(vec![Value::Text(&identity.group)]),
        ),
    ])
    .document()
}

/// Where the parts of a bundle are, for the signer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundle {
    pub app: PathBuf,
    pub extension: PathBuf,
    /// To sign the extension with. The file lies next to the bundle, not in it.
    pub entitlements: PathBuf,
}

/// Write the application bundle `Cascade.app` to the directory `out`, with the program `extension` as the executable of the extension and `host` as that of the application. It is not signed.
///
/// # Errors
/// Fails when a file cannot be read or written, or when `out` has such a bundle.
pub fn write(
    identity: &BundleIdentity,
    extension: &Path,
    host: &Path,
    out: &Path,
) -> io::Result<Bundle> {
    let app = out.join(format!("{HOST_NAME}.app"));
    fs::create_dir_all(out)?;
    fs::create_dir(&app)?;
    let appex = app.join(format!("Contents/Extensions/{EXTENSION_NAME}.appex"));
    for (bundle, name, program, info) in [
        (&app, HOST_NAME, host, host_info(identity)),
        (&appex, EXTENSION_NAME, extension, extension_info(identity)),
    ] {
        let contents = bundle.join("Contents");
        fs::create_dir_all(contents.join("MacOS"))?;
        fs::write(contents.join("Info.plist"), info)?;
        fs::copy(program, contents.join("MacOS").join(name))?;
    }
    let entitlements = out.join("extension.entitlements");
    fs::write(&entitlements, extension_entitlements(identity))?;
    Ok(Bundle {
        app,
        extension: appex,
        entitlements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> BundleIdentity {
        BundleIdentity::new("org.example.cascade", "group.org.example.cascade").unwrap()
    }

    #[test]
    fn an_identifier_that_would_need_escaping_is_refused() {
        for wrong in ["", "a b", "<string/>", "a&b", "../up", "a\nb"] {
            assert!(BundleIdentity::new(wrong, "group.example").is_err());
            assert!(BundleIdentity::new("org.example", wrong).is_err());
        }
    }

    #[test]
    fn a_bundle_holds_both_programs_where_their_property_lists_say() {
        let dir = tempfile::tempdir().unwrap();
        let (extension, host) = (dir.path().join("extension"), dir.path().join("host"));
        fs::write(&extension, b"extension").unwrap();
        fs::write(&host, b"host").unwrap();
        let out = dir.path().join("out");
        let bundle = write(&identity(), &extension, &host, &out).unwrap();
        for (bundle, name, content) in [
            (&bundle.app, "Cascade", b"host".as_slice()),
            (&bundle.extension, "CascadeFileSystem", b"extension"),
        ] {
            let contents = bundle.join("Contents");
            assert_eq!(
                fs::read(contents.join("MacOS").join(name)).unwrap(),
                content
            );
            let info = fs::read_to_string(contents.join("Info.plist")).unwrap();
            assert!(info.contains(&format!(
                "<key>CFBundleExecutable</key><string>{name}</string>"
            )));
        }
        assert!(bundle.extension.starts_with(&bundle.app));
        // A second bundle never mixes with the first.
        assert!(write(&identity(), &extension, &host, &out).is_err());
    }

    /// Reads the property lists as macOS does.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_extension_offers_generic_urls_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Info.plist");
        let read = |text: String| {
            fs::write(&path, text).unwrap();
            let output = std::process::Command::new("/usr/bin/plutil")
                .args(["-convert", "json", "-o", "-"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
        };
        let info = read(extension_info(&identity()));
        assert_eq!(info[GROUP_KEY], "group.org.example.cascade");
        let attributes = &info["EXAppExtensionAttributes"];
        assert_eq!(attributes["EXExtensionPrincipalClass"], PRINCIPAL_CLASS);
        assert_eq!(attributes["FSSupportsGenericURLResources"], true);
        assert_eq!(
            attributes["FSSupportedSchemes"],
            serde_json::json!([SCHEME])
        );
        for other in [
            "FSSupportsBlockResources",
            "FSSupportsPathURLs",
            "FSSupportsServerURLs",
        ] {
            assert_eq!(attributes[other], false, "{other}");
        }
        let entitlements = read(extension_entitlements(&identity()));
        assert_eq!(
            entitlements["com.apple.security.application-groups"],
            serde_json::json!(["group.org.example.cascade"])
        );
        assert_eq!(entitlements["com.apple.security.app-sandbox"], true);
        assert_eq!(read(host_info(&identity()))["LSUIElement"], true);
    }
}
