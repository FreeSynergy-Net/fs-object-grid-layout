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

/// The least width a person may drag a column to, in logical pixels.
pub const MIN_PX: u32 = 40;

/// The most width a person may drag a column to, in logical pixels.
pub const MAX_PX: u32 = 2000;

impl ColumnWidth {
    /// A fixed width of `pixels`, kept between [`MIN_PX`] and [`MAX_PX`]: a dragged border can neither make a column vanish nor push it off the
    /// screen. The bounds are for DRAGS only: the text reader keeps every whole width above zero that a stored layout carries (`width=5` stays 5),
    /// and the code that draws a column keeps its own room within the table.
    #[must_use]
    pub fn fixed_clamped(pixels: u32) -> Self {
        let kept = pixels.clamp(MIN_PX, MAX_PX);
        Self::Fixed(u16::try_from(kept).unwrap_or(u16::MAX))
    }
}
