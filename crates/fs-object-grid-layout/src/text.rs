//! The text form of a grid layout: what a record of the settings module stores.
//!
//! Pattern: Value Object with a strict reader – one entry per line: the column id, then optional words in any order: `hidden`, `width=<pixels>`, `width=auto` or
//! `share=<weight>` (a width or share is a whole number above 0; each word at most once, and a width and a share never together). An id is 1 to 32 characters of `a-z`, `0-9` and `-`. The reader refuses what it does not know (a stored text from a newer
//! version is not guessed at), a repeated id and more than [`MOST_ENTRIES`] lines, and it bounds the text before it reads. `parse(to_text(x)) == x`.

use crate::{ColumnSetting, ColumnWidth, GridLayout, MOST_ENTRIES, column_id_fine};

/// The most bytes of text the reader looks at.
pub const TEXT_MOST: usize = 8 * 1024;

/// Why a text is no grid layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LayoutProblem {
    /// The text is longer than [`TEXT_MOST`] bytes.
    TooLong,
    /// More than [`MOST_ENTRIES`] entries.
    TooMany,
    /// A column id that is not 1 to 32 characters of `a-z`, `0-9` and `-`.
    BadId,
    /// A word after the id that the reader does not know, or a number that is no whole width.
    BadWord,
    /// The same id in two entries.
    Twice,
}

impl LayoutProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TooLong => "TooLong",
            Self::TooMany => "TooMany",
            Self::BadId => "BadId",
            Self::BadWord => "BadWord",
            Self::Twice => "Twice",
        }
    }
}

impl std::fmt::Display for LayoutProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for LayoutProblem {}

/// A whole number from 1 to 65535.
fn whole(text: &str) -> Result<u16, LayoutProblem> {
    match text.parse::<u16>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(LayoutProblem::BadWord),
    }
}

impl GridLayout {
    /// The text form: one line per entry.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        // an entry whose id the reader would refuse is not written: a layout built in code never writes a raw id (no forged line)
        for entry in self.columns.iter().filter(|e| column_id_fine(&e.id)) {
            out.push_str(&entry.id);
            if entry.hidden {
                out.push_str(" hidden");
            }
            match entry.width {
                Some(ColumnWidth::Fixed(pixels)) => {
                    out.push_str(" width=");
                    out.push_str(&pixels.to_string());
                }
                Some(ColumnWidth::Share(weight)) => {
                    out.push_str(" share=");
                    out.push_str(&weight.to_string());
                }
                Some(ColumnWidth::Auto) => out.push_str(" width=auto"),
                None => {}
            }
            out.push('\n');
        }
        out
    }

    /// Reads the text form.
    ///
    /// # Errors
    /// The first fault found: [`LayoutProblem`].
    pub fn parse(text: &str) -> Result<Self, LayoutProblem> {
        if text.len() > TEXT_MOST {
            return Err(LayoutProblem::TooLong);
        }
        let mut columns: Vec<ColumnSetting> = Vec::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if columns.len() == MOST_ENTRIES {
                return Err(LayoutProblem::TooMany);
            }
            let mut words = line.split_whitespace();
            let id = words.next().unwrap_or_default();
            if !column_id_fine(id) {
                return Err(LayoutProblem::BadId);
            }
            if columns.iter().any(|c| c.id == id) {
                return Err(LayoutProblem::Twice);
            }
            let mut entry = ColumnSetting::new(id);
            let mut said_hidden = false;
            for word in words {
                if word == "hidden" {
                    if std::mem::replace(&mut said_hidden, true) {
                        return Err(LayoutProblem::BadWord);
                    }
                    entry.hidden = true;
                    continue;
                }
                // a width or a share: once, and not both
                if entry.width.is_some() {
                    return Err(LayoutProblem::BadWord);
                }
                entry.width = Some(if word == "width=auto" {
                    ColumnWidth::Auto
                } else if let Some(n) = word.strip_prefix("width=") {
                    ColumnWidth::Fixed(whole(n)?)
                } else if let Some(n) = word.strip_prefix("share=") {
                    ColumnWidth::Share(whole(n)?)
                } else {
                    return Err(LayoutProblem::BadWord);
                });
            }
            columns.push(entry);
        }
        Ok(Self { columns })
    }
}
