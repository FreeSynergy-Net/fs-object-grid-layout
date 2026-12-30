//! `GridLayoutKind`: the kind of object "grid layout".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{GridLayout, LayoutProblem};

/// The kind of object "grid layout". Make one with `Object::<GridLayoutKind>::make(id, "name\nsize hidden\n")`.
#[derive(Clone, Copy, Debug)]
pub struct GridLayoutKind;

impl Declared for GridLayoutKind {
    const NAME: &'static str = "grid-layout";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for GridLayoutKind {
    type Value = GridLayout;
    type Problem = LayoutProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<GridLayout, LayoutProblem> {
        GridLayout::parse(raw)
    }

    fn text(value: &GridLayout) -> String {
        value.to_text()
    }
}
