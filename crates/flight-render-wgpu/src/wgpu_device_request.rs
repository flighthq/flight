//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17: render-wgpu contracts carry native wgpu values; hosts pass their wgpu adapter, features and limits

//! What a host asks the adapter for when it requests Flight's device (TS `wgpuDeviceRequest.ts`):
//! every optional feature a public Flight function is gated on, from one list every host shares.

/// The optional device features Flight's public API gates on (TS `WGPU_OPTIONAL_FEATURES`):
/// - BC, ETC2 and ASTC texture compression: `create_wgpu_texture` and `explain_wgpu_texture` for
///   compressed formats, and the compressed texture upload path.
/// - Immediates: a custom draw pipeline with immediate data (`explain_wgpu_immediate_data`).
pub const WGPU_OPTIONAL_FEATURES: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
    .union(wgpu::Features::TEXTURE_COMPRESSION_ETC2)
    .union(wgpu::Features::TEXTURE_COMPRESSION_ASTC)
    .union(wgpu::Features::IMMEDIATES);

/// The optional features to request from `adapter`: those of `WGPU_OPTIONAL_FEATURES` it offers
/// (TS `getWgpuRequestedFeatures`).
pub fn get_wgpu_requested_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    return adapter.features() & WGPU_OPTIONAL_FEATURES;
}

/// `limits` raised to what the requested features need from `adapter` (TS
/// `getWgpuRequestedLimits`): with immediates offered, the adapter's whole immediate data size,
/// since the default of 0 leaves the feature unusable.
pub fn get_wgpu_requested_limits(adapter: &wgpu::Adapter, limits: wgpu::Limits) -> wgpu::Limits {
    let mut requested = limits;
    if get_wgpu_requested_features(adapter).contains(wgpu::Features::IMMEDIATES) {
        requested.max_immediate_size = adapter.limits().max_immediate_size;
    }
    return requested;
}
