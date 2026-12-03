//! flight-compiler: rust-only

use flight_node::{
    APPEARANCE_FLAGS, add_appearance_flags, any_appearance_flags, clear_appearance_flags,
    has_appearance_flags, remove_appearance_flags,
};

#[test]
fn preserves_the_named_masks_and_the_typescript_signed_high_bit() {
    assert_eq!(
        APPEARANCE_FLAGS,
        &[
            ("None", 0),
            ("Visible", 1),
            ("Alpha", 2),
            ("BlendMode", 4),
            ("Clip", 8),
            ("Any", -2_147_483_648),
        ]
    );
    let visible = APPEARANCE_FLAGS[1].1;
    let high_bit = APPEARANCE_FLAGS[5].1;
    let mask = add_appearance_flags(visible, high_bit);
    assert!(any_appearance_flags(mask, visible));
    assert!(has_appearance_flags(mask, visible | high_bit));
    assert_eq!(remove_appearance_flags(mask, high_bit), visible);
    assert_eq!(clear_appearance_flags(), APPEARANCE_FLAGS[0].1);
}
