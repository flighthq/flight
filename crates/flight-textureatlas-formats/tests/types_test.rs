//! flight-compiler: rust-only

use flight_textureatlas_formats::*;

mod get_texture_atlas_frame_tag_direction_string {
    use super::*;

    #[test]
    fn returns_every_exact_schema_literal() {
        assert_eq!(
            get_texture_atlas_frame_tag_direction_string(TextureAtlasFrameTagDirection::Forward),
            "forward"
        );
        assert_eq!(
            get_texture_atlas_frame_tag_direction_string(TextureAtlasFrameTagDirection::PingPong),
            "pingpong"
        );
        assert_eq!(
            get_texture_atlas_frame_tag_direction_string(
                TextureAtlasFrameTagDirection::PingPongReverse,
            ),
            "pingpong_reverse"
        );
        assert_eq!(
            get_texture_atlas_frame_tag_direction_string(TextureAtlasFrameTagDirection::Reverse),
            "reverse"
        );
    }
}

mod parse_texture_atlas_frame_tag_direction {
    use super::*;

    #[test]
    fn parses_only_the_exact_schema_literals() {
        assert_eq!(
            parse_texture_atlas_frame_tag_direction("forward"),
            Some(TextureAtlasFrameTagDirection::Forward)
        );
        assert_eq!(
            parse_texture_atlas_frame_tag_direction("pingpong"),
            Some(TextureAtlasFrameTagDirection::PingPong)
        );
        assert_eq!(
            parse_texture_atlas_frame_tag_direction("pingpong_reverse"),
            Some(TextureAtlasFrameTagDirection::PingPongReverse)
        );
        assert_eq!(
            parse_texture_atlas_frame_tag_direction("reverse"),
            Some(TextureAtlasFrameTagDirection::Reverse)
        );
        assert_eq!(parse_texture_atlas_frame_tag_direction("Forward"), None);
    }
}

mod texture_atlas_format_kind_aseprite {
    use super::*;

    #[test]
    fn returns_the_exact_format_kind() {
        assert_eq!(texture_atlas_format_kind_aseprite(), "aseprite");
    }
}

mod texture_atlas_format_kind_cocos_plist {
    use super::*;

    #[test]
    fn returns_the_exact_format_kind() {
        assert_eq!(texture_atlas_format_kind_cocos_plist(), "cocosPlist");
    }
}

mod texture_atlas_format_kind_libgdx_atlas {
    use super::*;

    #[test]
    fn returns_the_exact_format_kind() {
        assert_eq!(texture_atlas_format_kind_libgdx_atlas(), "libgdxAtlas");
    }
}

mod texture_atlas_format_kind_starling {
    use super::*;

    #[test]
    fn returns_the_exact_format_kind() {
        assert_eq!(texture_atlas_format_kind_starling(), "starling");
    }
}

mod texture_atlas_format_kind_texture_packer {
    use super::*;

    #[test]
    fn returns_the_exact_format_kind() {
        assert_eq!(texture_atlas_format_kind_texture_packer(), "texturePacker");
    }
}
