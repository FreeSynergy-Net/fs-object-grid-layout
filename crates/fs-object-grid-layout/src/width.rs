//! How much room a column takes.
//!
//! Pattern: Value Object (a closed set of three words).

/// How much room a column takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnWidth {
    /// What the words of the column need (the default).
    #[default]
    Auto,
    /// Exactly this many logical pixels (a whole number, as the `side-width` of the workbench).
    Fixed(u16),
    /// A weight of the room the fixed columns leave over.
    Share(u16),
}
