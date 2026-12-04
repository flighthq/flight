//! flight-compiler: target-native

use flight_skeleton2d_formats::contract::*;

use crate::support::with_empty_dragon_bones_timeline;

mod dragon_bones_bone_timeline_handler {
    use super::*;

    #[test]
    fn accepts_an_animation_without_bone_timelines() {
        with_empty_dragon_bones_timeline(|context, animation| {
            dragon_bones_bone_timeline_handler(context, "empty", animation);
        });
    }
}

mod dragon_bones_bone_timeline_reader {
    use super::*;

    #[test]
    fn returns_a_callable_handler() {
        with_empty_dragon_bones_timeline(|context, animation| {
            DRAGON_BONES_BONE_TIMELINE_READER(context, "empty", animation);
        });
    }
}
