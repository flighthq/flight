//! flight-compiler: rust-only

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_textlayout::contract::create_text_layout_measure_state;
use flight_textshaper::{HostTextShaperCapability, TextFontMetricsFunction};

use crate::types::TextLayoutContext;

// flight-lint: allow(conform-extra) D5 caller-owned context replaces the source package's measure and guard globals
pub fn create_text_layout_context(
    host_text_shaper: Option<HostTextShaperCapability>,
) -> Ref<TextLayoutContext> {
    return Arc::new(RwLock::new(TextLayoutContext {
        guard: None,
        host_text_shaper,
        measure_state: create_text_layout_measure_state(),
    }));
}

// flight-lint: allow(conform-extra) D5 reads the caller-owned context that replaces the source package's measure and guard globals
/// The font metrics of the host text shaper `context` carries, when that shaper reads them; text
/// layout takes line ascent and descent from them in place of the size approximation.
pub fn get_text_layout_context_font_metrics(
    context: &TextLayoutContext,
) -> Option<TextFontMetricsFunction> {
    return context
        .host_text_shaper
        .as_ref()
        .and_then(|shaper| shaper.get_font_metrics.clone());
}
