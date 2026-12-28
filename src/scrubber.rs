// SPDX-License-Identifier: MIT OR Apache-2.0

//! Removing known secrets from text and error chains (DESIGN section 5).
//!
//! Limits, stated as part of the contract: the scrubber finds a secret it was told about in two forms, its plain
//! bytes and its `Debug`-escaped text. A secret transformed any other way (base64, percent-encoded, JSON-escaped where
//! that differs, truncated, split across lines) is not found.

use crate::secret::{PLACEHOLDER, Secret};
use core::fmt;
use std::error::Error;
use zeroize::Zeroize;

/// The fewest bytes a registered secret may have. Shorter ones would blank ordinary words.
pub const MIN_SECRET_LEN: usize = 4;

/// Why a secret could not be registered. Carries lengths only, never the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterError {
    /// The secret is empty; it would match everywhere.
    Empty,
    /// The secret is shorter than [`MIN_SECRET_LEN`].
    TooShort {
        /// Length of the refused secret, in bytes.
        len: usize,
    },
    /// The secret's bytes are not valid UTF-8. The scrubber cleans `&str` text, so such a secret could never appear in
    /// it as written, and matching it piecewise could cut a character in half.
    NotUtf8,
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegisterError::Empty => f.write_str(
                "this secret is empty; the scrubber would match everywhere, so it was not registered",
            ),
            RegisterError::NotUtf8 => f.write_str(
                "this secret is not valid UTF-8; the scrubber cleans text, so it cannot find it and it was not registered",
            ),
            RegisterError::TooShort { len } => write!(
                f,
                "this secret is {len} bytes; the scrubber needs at least {MIN_SECRET_LEN} so it does not blank ordinary words"
            ),
        }
    }
}

impl Error for RegisterError {}

/// Removes registered secrets from strings and error chains.
#[derive(Default)]
pub struct Scrubber {
    /// The registered values; `clean` removes every match, and overlapping matches as one span.
    secrets: Vec<Secret<String>>,
    /// The `Debug`-escaped form of each secret that has one (it holds `"`, `\\`, a control
    /// character or a non-printable Unicode character).
    escaped: Vec<Secret<String>>,
}

impl Scrubber {
    /// An empty scrubber (it removes nothing until secrets are registered).
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a secret (a `Secret<String>`, `Secret<Vec<u8>>` or any `Secret<T>` whose bytes are valid UTF-8).
    ///
    /// Refuses an empty, too-short or non-UTF-8 one with a named [`RegisterError`]; never skips it silently. A refusal
    /// changes nothing: the scrubber keeps every secret registered before it, so the caller can log the error and go
    /// on, or fail startup, as it prefers.
    pub fn register<T: Zeroize + AsRef<[u8]>>(
        &mut self,
        secret: &Secret<T>,
    ) -> Result<(), RegisterError> {
        let bytes = secret.expose().as_ref();
        if bytes.is_empty() {
            return Err(RegisterError::Empty);
        }
        let value = core::str::from_utf8(bytes).map_err(|_| RegisterError::NotUtf8)?;
        if value.len() < MIN_SECRET_LEN {
            return Err(RegisterError::TooShort { len: value.len() });
        }
        let quoted = Secret::new(format!("{value:?}"));
        let inner = &quoted.expose()[1..quoted.expose().len() - 1];
        if inner != value {
            self.escaped.push(Secret::new(inner.to_owned()));
        }
        self.secrets.push(Secret::new(value.to_owned()));
        Ok(())
    }

    /// How many secrets are registered; registering one twice counts twice.
    pub fn len(&self) -> usize {
        self.secrets.len()
    }

    /// True when nothing is registered.
    pub fn is_empty(&self) -> bool {
        self.secrets.is_empty()
    }

    /// True when `text` contains any registered secret, as written or `Debug`-escaped.
    pub fn appears_in(&self, text: &str) -> bool {
        self.forms().any(|s| text.contains(s))
    }

    /// Every text to look for: each secret, and its escaped form where that differs.
    fn forms(&self) -> impl Iterator<Item = &str> {
        self.secrets
            .iter()
            .chain(&self.escaped)
            .map(|s| s.expose().as_str())
    }

    /// Replaces every occurrence of every registered secret with [`PLACEHOLDER`]. Matches that overlap (one secret
    /// inside another, sharing an end, or touching) are removed as one span with one placeholder. Replaced text is not
    /// rescanned.
    pub fn clean(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        // The end of the span being removed.
        let mut covered: Option<usize> = None;
        for (i, c) in text.char_indices() {
            let rest = &text[i..];
            // Every position is tried, including inside a span, so a match that starts there can extend it.
            if let Some(len) = self
                .forms()
                .filter(|s| rest.starts_with(s))
                .map(str::len)
                .max()
            {
                if covered.is_none_or(|end| i > end) {
                    out.push_str(PLACEHOLDER);
                }
                covered = covered.max(Some(i + len));
            }
            if covered.is_none_or(|end| i >= end) {
                out.push(c);
            }
        }
        out
    }

    /// Whole-message mode: if any secret appears, returns `<redacted>: the message quoted a secret value` in place of the
    /// entire message; otherwise returns the message.
    pub fn clean_or_drop(&self, text: &str) -> String {
        if self.appears_in(text) {
            format!("{PLACEHOLDER}: the message quoted a secret value")
        } else {
            text.to_owned()
        }
    }

    /// The error's message and every `source()` below it, joined with `": "`, cleaned.
    pub fn clean_error(&self, err: &(dyn Error + 'static)) -> String {
        let mut text = err.to_string();
        let mut cur = err.source();
        while let Some(e) = cur {
            text.push_str(": ");
            text.push_str(&e.to_string());
            cur = e.source();
        }
        self.clean(&text)
    }

    /// The `Debug` rendering of any value, cleaned (for a wrapped error whose `Debug` quotes its input).
    pub fn clean_debug<T: fmt::Debug + ?Sized>(&self, value: &T) -> String {
        self.clean(&format!("{value:?}"))
    }
}

impl fmt::Debug for Scrubber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Scrubber({} secrets)", self.secrets.len())
    }
}
