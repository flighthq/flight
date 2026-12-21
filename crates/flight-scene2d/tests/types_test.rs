//! flight-compiler: rust-only
//! Checks Rust node kind accessors against their TypeScript literals.

use flight_scene2d::{display_object_kind, html_view_kind, scale9_sprite_kind, sprite_kind};

mod display_object_kind {
    use super::*;

    #[test]
    fn returns_the_exact_node_kind() {
        assert_eq!(display_object_kind(), "DisplayObject");
    }
}

mod html_view_kind {
    use super::*;

    #[test]
    fn returns_the_exact_node_kind() {
        assert_eq!(html_view_kind(), "HtmlView");
    }
}

mod scale9_sprite_kind {
    use super::*;

    #[test]
    fn returns_the_exact_node_kind() {
        assert_eq!(scale9_sprite_kind(), "Scale9Sprite");
    }
}

mod sprite_kind {
    use super::*;

    #[test]
    fn returns_the_exact_node_kind() {
        assert_eq!(sprite_kind(), "Sprite");
    }
}
