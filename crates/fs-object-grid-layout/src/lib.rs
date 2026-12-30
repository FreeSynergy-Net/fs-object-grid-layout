//! Pattern: Value kind of the object contract – the layout a person sets for one grid as a kind of object (`GridLayoutKind`), with its value
//! [`GridLayout`] (entries by the stable id of a column), its room value [`ColumnWidth`], its text form and its key [`GridKey`].
//!
//! The crate is the ONE home of the stored shape: the settings module that stores a layout and the compositor that applies it both depend on it,
//! and it depends on neither (a backend never depends on a frontend). Applying a layout to a grid and the person's actions on a grid are not
//! here: they need the grid, which belongs to the component crate.
//!
//! The kind declares: open marking, sight `Owner` (a layout is the person's own), AI ceiling `Read`. A weakening is a breaking change of the
//! kind: the golden row in `tests/declaration.rs` turns red and forces the `VERSION` step in the same head.
//!
//! The crate depends on `fs-core-objects` only: no other kernel crate.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod key;
mod kind;
mod layout;
mod text;
mod width;

pub use key::{GridKey, KeyProblem, PART_MOST};
pub use kind::GridLayoutKind;
pub use layout::{COLUMN_ID_MOST, ColumnSetting, GridLayout, MOST_ENTRIES, column_id_fine};
pub use text::{LayoutProblem, TEXT_MOST};
pub use width::{ColumnWidth, MAX_PX, MIN_PX};
