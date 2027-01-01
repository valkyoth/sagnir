use sagnir_core::{BoundedName, NAME_MAX_BYTES, SagnirError};

pub const TITLE_MAX_BYTES: usize = 256;

/// Single-line intent text, not a path, identifier, or trusted terminal markup.
/// Keep the original UTF-8 bytes; do not normalize, trim or silently truncate.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ChangeTitle<'a>(&'a str);

impl<'a> ChangeTitle<'a> {
    pub fn new(value: &'a str) -> Result<Self, SagnirError> {
        if value.len() > TITLE_MAX_BYTES {
            return Err(SagnirError::NameTooLong);
        }
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(SagnirError::EmptyName);
        }
        if trimmed.len() != value.len()
            || value.starts_with(['\u{200c}', '\u{200d}'])
            || value.ends_with(['\u{200c}', '\u{200d}'])
            || value.chars().any(unsafe_for_title)
        {
            return Err(SagnirError::InvalidNameByte);
        }
        Ok(Self(value))
    }

    pub(crate) const fn from_name(name: BoundedName<'a>) -> Self {
        // BoundedName accepts only printable ASCII without whitespace.
        const { assert!(NAME_MAX_BYTES <= TITLE_MAX_BYTES) };
        Self(name.as_str())
    }

    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

// Reject line separators, bidi formatting controls and hidden break markers.
// Keep internal joiners used by scripts that need them for correct rendering.
fn unsafe_for_title(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{ad}' | '\u{61c}' | '\u{200b}' | '\u{200e}' | '\u{200f}'
                | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
        )
}

impl core::fmt::Debug for ChangeTitle<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("ChangeTitle([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::format;

    #[test]
    fn intent_is_not_a_path_and_preserves_exact_unicode() -> Result<(), SagnirError> {
        for title in [
            "add login timeout",
            "fix: handle .saga/config.toml",
            "\u{c5}terst\u{e4}ll  v\u{e4}rlden",
            "\u{4fee}\u{590d}\u{8d85}\u{65f6}",
            "\u{645}\u{6cc}\u{200c}\u{631}\u{648}\u{645}",
        ] {
            let parsed = ChangeTitle::new(title)?;
            assert_eq!(parsed.as_str(), title);
            assert_eq!(format!("{parsed:?}"), "ChangeTitle([redacted])");
            assert!(BoundedName::new(title).is_err());
        }
        assert_ne!(ChangeTitle::new("e\u{301}")?, ChangeTitle::new("\u{e9}")?);
        Ok(())
    }

    #[test]
    fn bounds_are_bytes_and_never_truncate() -> Result<(), SagnirError> {
        for exact in [
            "x".repeat(256),
            "\u{e9}".repeat(128),
            "\u{10000}".repeat(64),
        ] {
            assert_eq!(ChangeTitle::new(&exact)?.as_str(), exact);
            assert_eq!(
                ChangeTitle::new(&format!("{exact}x")),
                Err(SagnirError::NameTooLong)
            );
        }
        Ok(())
    }

    #[test]
    fn rejects_blank_edges_controls_and_direction_overrides() {
        for blank in ["", " ", "\u{a0}", " \t\n"] {
            assert_eq!(ChangeTitle::new(blank), Err(SagnirError::EmptyName));
        }
        for text in [" x", "x ", "x\u{a0}", "\u{200d}", "x\u{200c}", "\u{200d}x"] {
            assert_eq!(ChangeTitle::new(text), Err(SagnirError::InvalidNameByte));
        }
        for ch in ('\0'..='\u{1f}')
            .chain('\u{7f}'..='\u{9f}')
            .chain([
                '\u{ad}', '\u{61c}', '\u{200b}', '\u{200e}', '\u{200f}', '\u{feff}',
            ])
            .chain('\u{2028}'..='\u{202e}')
            .chain('\u{2060}'..='\u{206f}')
        {
            assert_eq!(
                ChangeTitle::new(&format!("fix{ch}approved")),
                Err(SagnirError::InvalidNameByte)
            );
        }
    }
}
