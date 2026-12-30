//! Rows of the text form of a grid layout: the strict reader, the writer that never writes a raw id, and the bounds.
//!
//! Pattern: Table of cases – each row names one rule of the text and proves it.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_object_grid_layout::{
    ColumnSetting, ColumnWidth, GridLayout, LayoutProblem, MOST_ENTRIES, TEXT_MOST, column_id_fine,
};

fn layout() -> GridLayout {
    GridLayout {
        columns: vec![
            ColumnSetting::new("size"),
            ColumnSetting {
                width: Some(ColumnWidth::Fixed(120)),
                ..ColumnSetting::new("name")
            },
            ColumnSetting {
                hidden: true,
                ..ColumnSetting::new("version")
            },
            ColumnSetting {
                width: Some(ColumnWidth::Share(2)),
                ..ColumnSetting::new("notes")
            },
        ],
    }
}

#[test]
fn the_text_form_round_trips() {
    let text = layout().to_text();
    assert_eq!(
        text,
        "size\nname width=120\nversion hidden\nnotes share=2\n"
    );
    assert_eq!(GridLayout::parse(&text), Ok(layout()));
    assert_eq!(GridLayout::parse(""), Ok(GridLayout::default()));
}

#[test]
fn the_reader_refuses_what_it_does_not_know() {
    use LayoutProblem::{BadId, BadWord, TooLong, TooMany, Twice};
    assert_eq!(GridLayout::parse("Name"), Err(BadId));
    assert_eq!(GridLayout::parse("a b"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=-1"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=70000"), Err(BadWord));
    assert_eq!(GridLayout::parse("a\na hidden"), Err(Twice));
    let many = (0..=MOST_ENTRIES).fold(String::new(), |mut all, n| {
        all.push('c');
        all.push_str(&n.to_string());
        all.push('\n');
        all
    });
    assert_eq!(GridLayout::parse(&many), Err(TooMany));
    assert_eq!(GridLayout::parse(&"a".repeat(TEXT_MOST + 1)), Err(TooLong));
    assert_eq!(GridLayout::parse(&"a".repeat(33)), Err(BadId));
}

#[test]
fn back_to_auto_is_kept() {
    let layout = GridLayout {
        columns: vec![ColumnSetting {
            width: Some(ColumnWidth::Auto),
            ..ColumnSetting::new("size")
        }],
    };
    assert!(layout.to_text().contains("size width=auto"));
    assert_eq!(GridLayout::parse(&layout.to_text()), Ok(layout));
}

#[test]
fn a_repeated_word_a_width_with_a_share_and_a_zero_are_refused() {
    for bad in [
        "a hidden hidden",
        "a width=5 width=6",
        "a width=5 share=2",
        "a share=2 width=auto",
        "a width=0",
        "a share=0",
        "a width=",
    ] {
        assert_eq!(GridLayout::parse(bad), Err(LayoutProblem::BadWord), "{bad}");
    }
    assert!(GridLayout::parse("a hidden width=auto").is_ok());
}

#[test]
fn a_layout_built_in_code_never_writes_a_raw_id() {
    let layout = GridLayout {
        columns: vec![
            ColumnSetting::new("name"),
            ColumnSetting::new("x\ny hidden"),
            ColumnSetting::new("Bad Id"),
        ],
    };
    assert_eq!(layout.to_text(), "name\n");
}

#[test]
fn a_column_id_is_one_to_32_characters_of_lower_case_digits_and_hyphen() {
    for fine in ["a", "name", "col-1", &"a".repeat(32)] {
        assert!(column_id_fine(fine), "{fine:?}");
    }
    for bad in ["", "Name", "a b", "a_b", "x\\ny", &"a".repeat(33)] {
        assert!(!column_id_fine(bad), "{bad:?}");
    }
}
