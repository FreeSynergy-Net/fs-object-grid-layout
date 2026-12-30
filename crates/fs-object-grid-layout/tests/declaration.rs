//! The golden declaration row of the kind: a weakening (a lower marking, a narrower or wider sight, a higher ceiling) turns this red and
//! forces the `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Sight, declaration_of};
use fs_object_grid_layout::GridLayoutKind;

#[test]
fn the_golden_declaration_row_of_the_grid_layout_kind() {
    assert_eq!(
        declaration_of::<GridLayoutKind>(),
        Declaration::new(Marking::Open, Sight::Owner, AiCeiling::Read)
    );
    assert_eq!(GridLayoutKind::VERSION, 1);
    assert_eq!(GridLayoutKind::NAME, "grid-layout");
}
