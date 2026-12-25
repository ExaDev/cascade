//! The URL that names a presentation to the file system extension.
//!
//! It carries no path. The extension looks for a presentation in one directory only, so a URL that anybody may pass to `mount(8)` cannot have it serve another.

use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::policy::VolumeKind;

/// The scheme that the extension serves.
pub const SCHEME: &str = "cascade-tree";

/// The directory, inside the container that the host process and the extension share, that holds every presentation.
pub const PRESENTATIONS_DIR: &str = "presented";

/// Names one presentation and how it is mounted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeLocation {
    pub kind: VolumeKind,
    pub session: [u8; 16],
}

const fn word(kind: VolumeKind) -> &'static str {
    match kind {
        VolumeKind::Snapshot => "snapshot",
        VolumeKind::SingleWriter => "single-writer",
    }
}

fn hex(session: &[u8; 16]) -> String {
    session.iter().fold(String::new(), |mut text, byte| {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// Read what [`hex`] writes, and nothing else.
pub(crate) fn session_from_hex(text: &str) -> Option<[u8; 16]> {
    let mut session = [0; 16];
    if text.len() != 2 * session.len() {
        return None;
    }
    for (byte, digits) in session.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        for digit in digits {
            let value = match digit {
                b'0'..=b'9' => digit - b'0',
                b'a'..=b'f' => digit - b'a' + 10,
                _ => return None,
            };
            *byte = *byte << 4 | value;
        }
    }
    Some(session)
}

impl TreeLocation {
    /// The files of the presentation, below the directory `presentations`.
    #[must_use]
    pub fn content(&self, presentations: &Path) -> PathBuf {
        presentations.join(hex(&self.session)).join("content")
    }
}

impl fmt::Display for TreeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{SCHEME}://{}/{}", word(self.kind), hex(&self.session))
    }
}

/// The text is not a URL that [`TreeLocation`] writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotATreeLocation;

impl fmt::Display for NotATreeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a {SCHEME} URL of a presentation")
    }
}

impl std::error::Error for NotATreeLocation {}

impl FromStr for TreeLocation {
    type Err = NotATreeLocation;

    fn from_str(text: &str) -> Result<Self, NotATreeLocation> {
        let rest = text
            .strip_prefix(SCHEME)
            .and_then(|rest| rest.strip_prefix("://"));
        let (kind, session) = rest
            .and_then(|rest| rest.split_once('/'))
            .ok_or(NotATreeLocation)?;
        let kind = [VolumeKind::Snapshot, VolumeKind::SingleWriter]
            .into_iter()
            .find(|known| word(*known) == kind)
            .ok_or(NotATreeLocation)?;
        let session = session_from_hex(session).ok_or(NotATreeLocation)?;
        Ok(Self { kind, session })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn only_the_url_of_a_presentation_is_read() {
        let session = "00112233445566778899aabbccddeeff";
        let read = |text: String| text.parse::<TreeLocation>();
        assert!(read(format!("cascade-tree://snapshot/{session}")).is_ok());
        for wrong in [
            format!("https://snapshot/{session}"),
            format!("cascade-tree:/snapshot/{session}"),
            format!("cascade-tree://shared/{session}"),
            format!("cascade-tree://snapshot/{session}/"),
            format!("cascade-tree://snapshot/{session}/../other"),
            format!("cascade-tree://snapshot/{session}?writable"),
            format!("cascade-tree://snapshot/{}", session.to_uppercase()),
            format!("cascade-tree://user@snapshot/{session}"),
            "cascade-tree://snapshot/..".to_owned(),
            "cascade-tree://snapshot/".to_owned(),
            "cascade-tree://snapshot".to_owned(),
            String::new(),
        ] {
            assert_eq!(read(wrong.clone()), Err(NotATreeLocation), "{wrong}");
        }
    }

    proptest! {
        #[test]
        fn a_location_survives_its_url(session: [u8; 16], writable: bool) {
            let kind = if writable { VolumeKind::SingleWriter } else { VolumeKind::Snapshot };
            let location = TreeLocation { kind, session };
            prop_assert_eq!(location.to_string().parse(), Ok(location));
        }

        #[test]
        fn a_location_never_leaves_the_presentations(text in "cascade-tree://(snapshot|single-writer)/[0-9a-f./]{32}") {
            if let Ok(location) = text.parse::<TreeLocation>() {
                let content = location.content(Path::new("/base"));
                prop_assert_eq!(content.components().count(), 4);
                prop_assert!(content.components().all(|part| part.as_os_str() != ".."));
            }
        }

        #[test]
        fn a_presentation_has_one_directory(session: [u8; 16]) {
            let content = |kind| TreeLocation { kind, session }.content(Path::new("/base"));
            prop_assert_eq!(content(VolumeKind::Snapshot), content(VolumeKind::SingleWriter));
            prop_assert_eq!(content(VolumeKind::Snapshot).components().count(), 4);
        }
    }
}
