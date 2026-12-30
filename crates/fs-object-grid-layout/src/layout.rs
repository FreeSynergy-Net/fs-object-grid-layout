//! The layout of one grid: the entries in the order the person wants the columns, each by the stable id of its column (never a position).
//!
//! Pattern: Value Object – a plain list of entries; the text form is in `text`, the key in `key`.

use crate::ColumnWidth;

/// The most entries a layout keeps (data of the layout; a longer list is cut by the code that builds it, refused by the reader).
pub const MOST_ENTRIES: usize = 64;

/// The longest id of a column in a layout.
pub const COLUMN_ID_MOST: usize = 32;

/// Whether `id` is an id a layout can name: 1 to [`COLUMN_ID_MOST`] characters of `a-z`, `0-9` and `-`. Defined once: the reader of the text, the
/// writer and the grid that names its columns all use this.
#[must_use]
pub fn column_id_fine(id: &str) -> bool {
    (1..=COLUMN_ID_MOST).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// What the person set for one column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSetting {
    /// The id of the column.
    pub id: String,
    /// The column is not shown.
    pub hidden: bool,
    /// The room the person gave it; none = what the program says.
    pub width: Option<ColumnWidth>,
}

impl ColumnSetting {
    /// An entry for this column: shown, no width set.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            hidden: false,
            width: None,
        }
    }
}

/// The layout of one grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    /// The entries, in order; an id stands once (the first wins).
    pub columns: Vec<ColumnSetting>,
}
