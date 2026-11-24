//! flight-compiler: rust-only

use flight_spritesheet_formats::*;

#[test]
fn public_format_and_requirement_vocabularies_are_exact() {
    assert_eq!(SPRITESHEET_FORMAT_KIND_ASEPRITE, "Aseprite");
    assert_eq!(SPRITESHEET_FORMAT_KIND_COCOS_PLIST, "CocosPlist");
    assert_eq!(SPRITESHEET_FORMAT_KIND_LIBGDX_ATLAS, "LibgdxAtlas");
    assert_eq!(SPRITESHEET_FORMAT_KIND_STARLING, "Starling");
    assert_eq!(SPRITESHEET_FORMAT_KIND_TEXTURE_PACKER, "TexturePacker");
    assert_eq!(SPRITESHEET_REQUIREMENT_KEY_NAMESPACE, "spritesheet");
}

mod spritesheet_format_kind_aseprite {
    use flight_spritesheet_formats::spritesheet_format_kind_aseprite;

    #[test]
    fn returns_the_canonical_spritesheet_format_kind() {
        assert_eq!(spritesheet_format_kind_aseprite(), "Aseprite");
    }
}

mod spritesheet_format_kind_cocos_plist {
    use flight_spritesheet_formats::spritesheet_format_kind_cocos_plist;

    #[test]
    fn returns_the_canonical_spritesheet_format_kind() {
        assert_eq!(spritesheet_format_kind_cocos_plist(), "CocosPlist");
    }
}

mod spritesheet_format_kind_libgdx_atlas {
    use flight_spritesheet_formats::spritesheet_format_kind_libgdx_atlas;

    #[test]
    fn returns_the_canonical_spritesheet_format_kind() {
        assert_eq!(spritesheet_format_kind_libgdx_atlas(), "LibgdxAtlas");
    }
}

mod spritesheet_format_kind_starling {
    use flight_spritesheet_formats::spritesheet_format_kind_starling;

    #[test]
    fn returns_the_canonical_spritesheet_format_kind() {
        assert_eq!(spritesheet_format_kind_starling(), "Starling");
    }
}

mod spritesheet_format_kind_texture_packer {
    use flight_spritesheet_formats::spritesheet_format_kind_texture_packer;

    #[test]
    fn returns_the_canonical_spritesheet_format_kind() {
        assert_eq!(spritesheet_format_kind_texture_packer(), "TexturePacker");
    }
}
