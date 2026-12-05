//! flight-compiler: target-native

mod anchor_layout;
mod enable_layout_guards;
mod flex_layout;
mod grid_layout;
mod layout_state;
mod resolve_layout_tree;
mod types;

pub mod contract;

// Public lane: the names exported by the pinned TS `index.ts`, the Rust types and kind constants
// the public signatures require, and native kind getters. The initializer and D9e string
// conversions stay in `contract`.
pub use contract::ANCHOR_LAYOUT_KIND;
pub use contract::ANCHOR_LAYOUT_RESOLVER;
pub use contract::AnchorLayoutItemStyle;
pub use contract::ContainerStyle;
pub use contract::FLEX_LAYOUT_KIND;
pub use contract::FLEX_LAYOUT_RESOLVER;
pub use contract::FlexAlignSelf;
pub use contract::FlexBasis;
pub use contract::FlexLayoutAlign;
pub use contract::FlexLayoutContainerStyle;
pub use contract::FlexLayoutDirection;
pub use contract::FlexLayoutItemStyle;
pub use contract::FlexLayoutJustify;
pub use contract::FlexLayoutWrap;
pub use contract::GRID_LAYOUT_KIND;
pub use contract::GRID_LAYOUT_RESOLVER;
pub use contract::GridLayoutContainerStyle;
pub use contract::GridLayoutItemStyle;
pub use contract::GridLayoutTrack;
pub use contract::ItemStyle;
pub use contract::LayoutNode;
pub use contract::LayoutResolutionCallback;
pub use contract::LayoutResolutionExplanation;
pub use contract::LayoutResolutionFailureKind;
pub use contract::LayoutResolutionGuard;
pub use contract::LayoutResolver;
pub use contract::LayoutState;
pub use contract::LayoutTree;
pub use contract::ViewportAlign;
pub use contract::anchor_layout_kind;
pub use contract::create_layout_state;
pub use contract::enable_layout_guards;
pub use contract::enable_layout_guards_with;
pub use contract::explain_layout_resolution;
pub use contract::flex_layout_kind;
pub use contract::grid_layout_kind;
pub use contract::register_anchor_layout_resolver;
pub use contract::register_flex_layout_resolver;
pub use contract::register_grid_layout_resolver;
pub use contract::register_layout_resolver;
pub use contract::resolve_layout_tree;
