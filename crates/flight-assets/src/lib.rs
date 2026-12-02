//! flight-compiler: target-native

mod asset_library;
mod enable_asset_guards;
mod enums;
mod explain_asset_load;
mod sugar;
mod types;

#[cfg(test)]
#[path = "../../flight-loader/tests/mock_host.rs"]
mod test_host;

pub mod contract;

pub use asset_library::{
    acquire_asset, create_asset_descriptor, create_asset_library, create_grouped_asset_descriptor,
    dispose_asset_library, get_asset, get_asset_group_ids, get_asset_ids, get_asset_ref_count,
    load_asset_group, register_asset_descriptor, register_asset_loader, register_asset_manifest,
    release_asset, release_asset_group,
};
pub use enable_asset_guards::{
    are_asset_guards_enabled, disable_asset_guards, enable_asset_guards,
};
pub use enums::{AssetLoadStatus, get_asset_load_status_string, parse_asset_load_status};
pub use explain_asset_load::explain_asset_load;
pub use types::*;

pub use sugar::AssetLibraryMethods;
