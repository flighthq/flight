//! flight-compiler: target-native

use flight_skeleton2d_formats::contract::*;

use crate::support::with_empty_dragon_bones_section;

mod dragon_bones_animations_section_handler {
    use super::*;

    #[test]
    fn accepts_an_armature_without_animations() {
        with_empty_dragon_bones_section(|context| dragon_bones_animations_section_handler(context));
    }
}

mod dragon_bones_animations_section_reader {
    use super::*;

    #[test]
    fn returns_a_callable_handler() {
        with_empty_dragon_bones_section(|context| DRAGON_BONES_ANIMATIONS_SECTION_READER(context));
    }
}
