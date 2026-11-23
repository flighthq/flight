//! flight-compiler: rust-only

use crate::resource_resolution_state::ResourceResolutionState;

/// Projects an exact serialized label to its resolution state.
// flight-lint: allow(conform-extra) exposes the TypeScript state vocabulary as native values
pub fn resource_resolution_state(label: &str) -> Option<ResourceResolutionState> {
    return match label {
        "Failed" => Some(ResourceResolutionState::Failed),
        "Loading" => Some(ResourceResolutionState::Loading),
        "Resolved" => Some(ResourceResolutionState::Resolved),
        "Unresolved" => Some(ResourceResolutionState::Unresolved),
        _ => None,
    };
}
