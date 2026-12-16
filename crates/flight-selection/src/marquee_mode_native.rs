//! flight-compiler: rust-only

use crate::types::MarqueeSelectionMode;

// flight-lint: allow(conform-extra) D9e exact closed-string serialization helper
pub fn get_marquee_selection_mode_string(value: MarqueeSelectionMode) -> &'static str {
    return match value {
        MarqueeSelectionMode::Contain => "contain",
        MarqueeSelectionMode::Intersect => "intersect",
    };
}

// flight-lint: allow(conform-extra) D9e exact closed-string parsing helper
pub fn parse_marquee_selection_mode(value: &str) -> Option<MarqueeSelectionMode> {
    return match value {
        "contain" => Some(MarqueeSelectionMode::Contain),
        "intersect" => Some(MarqueeSelectionMode::Intersect),
        _ => None,
    };
}

impl MarqueeSelectionMode {
    pub fn as_str(self) -> &'static str {
        return get_marquee_selection_mode_string(self);
    }
}
