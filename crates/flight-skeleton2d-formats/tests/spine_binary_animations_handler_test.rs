//! flight-compiler: target-native

use flight_skeleton2d_formats::contract::*;

use crate::support::with_empty_spine_binary_section;

mod skip_spine_binary_animations_section {
    use super::*;
    #[test]
    fn consumes_an_empty_section() {
        with_empty_spine_binary_section(|c| skip_spine_binary_animations_section(c));
    }
}

mod spine_binary_animations_section_handler {
    use super::*;
    #[test]
    fn consumes_an_empty_section() {
        with_empty_spine_binary_section(|c| spine_binary_animations_section_handler(c));
    }
}

mod spine_binary_animations_section_reader {
    use super::*;
    use flight_skeleton2d_formats::SPINE_BINARY_ANIMATIONS_SECTION_READER;

    #[test]
    fn reads_an_animation_from_the_public_reader() {
        // One named animation, with zero timeline entries in each of its eight groups.
        const BYTES: &[u8] = &[1, 5, b'i', b'd', b'l', b'e', 0, 0, 0, 0, 0, 0, 0, 0, 0];
        with_empty_spine_binary_section(|context| {
            context.reader = create_spine_binary_reader(BYTES);
            SPINE_BINARY_ANIMATIONS_SECTION_READER(context);
            assert_eq!(context.animations.len(), 1);
            assert_eq!(context.animations[0].name, "idle");
            assert_eq!(context.reader.offset, BYTES.len());
        });
    }
}
