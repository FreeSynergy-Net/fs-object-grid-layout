# Changelog

Version = tag.

## 0.1.0

- Pre-release (AI help, Claude Sonnet 5.5): Working version, only lightly tested, may change.
- Added (AI help, Claude Sonnet 5.5): the value kind `GridLayoutKind` (name `grid-layout`) of the object contract (`fs-core-objects` 0.11.0): the value `GridLayout` (entries `ColumnSetting` by the id of a column: hidden, optional room), the room `ColumnWidth` (auto, fixed pixels, share), the checked column id `column_id_fine` (1 to 32 characters of `a-z`, `0-9`, `-`) and the text form: one line per column, the id, then `hidden`, `width=<pixels>`, `width=auto` or `share=<weight>`; the strict reader (`GridLayout::parse`: an unknown word, a repeated id, a repeated word, a zero room, more than 64 lines or more than 8 KiB is refused with a `LayoutProblem`) and the writer (`to_text`, never writes a raw id; `parse(to_text(x)) == x`).
- Added (AI help, Claude Sonnet 5.5): the key `GridKey` of the layout of one grid, `kind/frontend/grid`: the kind id the frontend extends AS WRITTEN (dot-divided words, so two programs never share a key and no display word is ever part of a key), then the id of the frontend and of the grid as kebab words; `new`, `parse`, `as_str`, refusals `KeyProblem`.
- Declaration: open marking, sight `Owner`, AI ceiling `Read` (a layout is the person's own, no secret). A weakening is a breaking change of the kind (golden row `tests/declaration.rs`). Rows: `tests/layout_text.rs`, `tests/key.rs`.
- Added (AI help, Claude Sonnet 5.5): `ColumnWidth::fixed_clamped(pixels)` with `MIN_PX` (40) and `MAX_PX` (2000): the width a dragged column border gives, kept between the two so a column can neither vanish nor leave the screen. Rows in `tests/width.rs`. The bounds are for drags only: the text reader keeps every whole width above zero (`width=5` stays 5).
