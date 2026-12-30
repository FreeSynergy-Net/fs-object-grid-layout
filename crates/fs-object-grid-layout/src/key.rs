//! The key of the layout of one grid: the place of the grid, one text, defined ONCE for every side (the compositor that applies the layout and
//! the settings module that stores it).
//!
//! Pattern: Value Object with a checked constructor – the key is `kind/frontend/grid`: the kind id the frontend extends AS WRITTEN (it is already
//! unique and checked, so two programs never share a key; a display word is never part of a key), the id of the frontend and the id of the
//! grid, the last two kebab words. The key is case-sensitive: `net.example.Tasks` and `net.example.tasks` are two keys (a kind id is kept exactly as
//! written, never folded).

/// The most characters of one part of the key.
pub const PART_MOST: usize = 128;

/// Why a key is refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyProblem {
    /// The kind id is no kind id: dot-divided words of letters, digits, `-` and `_`, each starting with a letter or digit, 1 to
    /// [`PART_MOST`] characters in all.
    BadKind,
    /// The frontend or the grid is no kebab word: 1 to [`PART_MOST`] characters of `a-z`, `0-9` and `-`, no hyphen at an end or twice.
    BadPart,
    /// The text is not three parts divided by `/`.
    BadShape,
}

/// The key of the layout of one grid.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridKey(String);

fn kebab(part: &str) -> bool {
    (1..=PART_MOST).contains(&part.len())
        && !part.starts_with('-')
        && !part.ends_with('-')
        && !part.contains("--")
        && part
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn kind_id(text: &str) -> bool {
    (1..=PART_MOST).contains(&text.len())
        && text.split('.').all(|word| {
            word.starts_with(|first: char| first.is_ascii_alphanumeric())
                && word
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

impl GridKey {
    /// The key of the grid `grid` of the frontend `frontend` of the program whose kind id is `kind`, as written in the description.
    ///
    /// # Errors
    /// [`KeyProblem::BadKind`] or [`KeyProblem::BadPart`].
    pub fn new(kind: &str, frontend: &str, grid: &str) -> Result<Self, KeyProblem> {
        if !kind_id(kind) {
            return Err(KeyProblem::BadKind);
        }
        if ![frontend, grid].into_iter().all(kebab) {
            return Err(KeyProblem::BadPart);
        }
        Ok(Self(format!("{kind}/{frontend}/{grid}")))
    }

    /// Reads a key from its text (the text a record holds).
    ///
    /// # Errors
    /// [`KeyProblem`].
    pub fn parse(text: &str) -> Result<Self, KeyProblem> {
        let mut parts = text.split('/');
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(kind), Some(frontend), Some(grid), None) => Self::new(kind, frontend, grid),
            _ => Err(KeyProblem::BadShape),
        }
    }

    /// The text of the key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
