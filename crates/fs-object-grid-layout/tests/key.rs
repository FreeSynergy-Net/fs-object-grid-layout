//! The key of the layout of one grid is defined once: the same kind id, frontend and grid give the same key on every side, and the kind id is
//! kept as written (two programs never share a key).
//!
//! Pattern: Example-based rows over `GridKey`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_object_grid_layout::{GridKey, KeyProblem, PART_MOST};

#[test]
fn the_kind_id_is_kept_as_written() {
    let key = GridKey::new("net.freesynergy.Tasks", "month", "events").unwrap();
    assert_eq!(key.as_str(), "net.freesynergy.Tasks/month/events");
    assert_eq!(GridKey::parse(key.as_str()), Ok(key));
}

#[test]
fn two_programs_with_the_same_last_word_have_two_keys() {
    let ours = GridKey::new("net.freesynergy.Tasks", "list", "main").unwrap();
    let other = GridKey::new("org.example.Tasks", "list", "main").unwrap();
    assert_ne!(ours, other);
    let upper = GridKey::new("net.example.HTTPServer", "a", "b").unwrap();
    let mixed = GridKey::new("net.example.HttpServer", "a", "b").unwrap();
    assert_ne!(upper, mixed);
}

#[test]
fn the_key_is_case_sensitive() {
    let upper = GridKey::new("net.example.Tasks", "a", "b").unwrap();
    let lower = GridKey::new("net.example.tasks", "a", "b").unwrap();
    assert_ne!(upper, lower);
    assert_ne!(upper.as_str(), lower.as_str());
}

#[test]
fn a_kind_id_that_is_none_is_refused() {
    for kind in [
        "",
        ".a",
        "a.",
        "a..b",
        "a b",
        "a/b",
        "-a",
        "a.-b",
        "net.freesynergy.Ta\nsks",
    ] {
        assert_eq!(
            GridKey::new(kind, "a", "b"),
            Err(KeyProblem::BadKind),
            "the kind {kind:?}"
        );
    }
    assert_eq!(
        GridKey::new(&"a".repeat(PART_MOST + 1), "a", "b"),
        Err(KeyProblem::BadKind)
    );
}

#[test]
fn a_frontend_or_a_grid_that_is_no_kebab_word_is_refused() {
    let kind = "net.freesynergy.Tasks";
    for bad in ["", "Month", "-a", "a-", "a--b", "a b", "a/b", "a_b"] {
        assert_eq!(
            GridKey::new(kind, bad, "b"),
            Err(KeyProblem::BadPart),
            "frontend {bad:?}"
        );
        assert_eq!(
            GridKey::new(kind, "a", bad),
            Err(KeyProblem::BadPart),
            "grid {bad:?}"
        );
    }
}

#[test]
fn a_text_that_is_not_three_parts_is_refused() {
    for bad in ["", "a", "a/b", "a/b/c/d"] {
        assert_eq!(GridKey::parse(bad), Err(KeyProblem::BadShape), "{bad:?}");
    }
    assert_eq!(GridKey::parse("a//c"), Err(KeyProblem::BadPart));
    assert_eq!(GridKey::parse("/b/c"), Err(KeyProblem::BadKind));
}
