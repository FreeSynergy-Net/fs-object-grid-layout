//! The bounds of a dragged column width.
//!
//! Pattern: Example-based rows over `ColumnWidth::fixed_clamped`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_object_grid_layout::{ColumnWidth, GridLayout, MAX_PX, MIN_PX};

#[test]
fn a_dragged_width_stays_between_the_least_and_the_most() {
    assert_eq!(ColumnWidth::fixed_clamped(0), ColumnWidth::Fixed(40));
    assert_eq!(ColumnWidth::fixed_clamped(39), ColumnWidth::Fixed(40));
    assert_eq!(ColumnWidth::fixed_clamped(40), ColumnWidth::Fixed(40));
    assert_eq!(ColumnWidth::fixed_clamped(300), ColumnWidth::Fixed(300));
    assert_eq!(ColumnWidth::fixed_clamped(2000), ColumnWidth::Fixed(2000));
    assert_eq!(ColumnWidth::fixed_clamped(2001), ColumnWidth::Fixed(2000));
    assert_eq!(
        ColumnWidth::fixed_clamped(u32::MAX),
        ColumnWidth::Fixed(2000)
    );
    assert_eq!((MIN_PX, MAX_PX), (40, 2000));
}

#[test]
fn a_clamped_width_is_a_width_the_text_form_keeps() {
    let text = "name width=2000\nsize width=40\n";
    let layout = GridLayout::parse(text).unwrap();
    assert_eq!(layout.to_text(), text);
    assert_eq!(
        layout.columns[0].width,
        Some(ColumnWidth::fixed_clamped(99_999))
    );
}

#[test]
fn the_bounds_are_for_drags_the_reader_keeps_a_stored_width() {
    let layout = GridLayout::parse("a width=5\nb width=65535\n").unwrap();
    assert_eq!(layout.columns[0].width, Some(ColumnWidth::Fixed(5)));
    assert_eq!(layout.columns[1].width, Some(ColumnWidth::Fixed(65_535)));
}
