//! Image-resource construction uses caller-owned metadata or live host-issued source identities.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn image_resource_construction_carriers_are_reachable_and_owned() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for signature in [
        "fn flight_create_compressed_image_data(",
        "fn flight_create_compressed_image_resource(",
        "fn flight_compressed_image_resource_as_texture_source(",
        "fn flight_free_compressed_image_data_arc(",
        "fn flight_create_image_resource(",
        "fn flight_create_image_resource_failure(",
        "fn flight_create_image_url_origin_context(",
        "fn flight_free_image_url_origin_context(",
        "fn flight_is_image_url_same_origin(",
    ] {
        assert!(wrappers.contains(signature), "missing {signature}");
        assert!(header.contains(&signature[3..signature.len() - 1]));
    }

    assert!(wrappers.contains(
        "let payload = unsafe { &*(payload as *const flight_sdk::Ref<Box<[u8]>>) }.clone();"
    ));
    assert!(wrappers.contains("container: unsafe { &*container }.clone(),"));
    assert!(wrappers.contains(
        "let source: flight_sdk::TextureSourceRef = resource.clone();"
    ));
    assert!(wrappers.contains("href: href.to_owned(),"));
    assert!(wrappers.contains("origin: origin.to_owned(),"));

    for row in [
        "function|flight_create_compressed_image_data|support|reachable|-",
        "produce|flight_create_compressed_image_data|Box<std::sync::Arc<flight_sdk::CompressedImageData>>",
        "function|flight_create_compressed_image_resource|surface|reachable|-",
        "function|flight_compressed_image_resource_as_texture_source|support|reachable|-",
        "produce|flight_compressed_image_resource_as_texture_source|Box<flight_sdk::TextureSourceRef>",
        "function|flight_create_image_resource_failure|surface|reachable|-",
        "function|flight_create_image_url_origin_context|support|reachable|-",
        "produce|flight_create_image_url_origin_context|Box<flight_sdk::ImageUrlOriginContext>",
        "function|flight_is_image_url_same_origin|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    let image_resource_row = if cfg!(feature = "host-image-wgpu") {
        "function|flight_create_image_resource|surface|reachable|-"
    } else {
        "function|flight_create_image_resource|surface|unreachable|Box<std::sync::Arc<flight_sdk::HostImageSource>>"
    };
    assert!(
        graph.lines().any(|actual| actual == image_resource_row),
        "missing {image_resource_row}"
    );

    for root in [
        "createCompressedImageResource",
        "createImageResourceFailure",
        "isImageUrlSameOrigin",
    ] {
        let row = format!("image\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }

    let image_resource_census = if cfg!(feature = "host-image-wgpu") {
        "image\tcreateImageResource\tgenerated\t"
    } else {
        "image\tcreateImageResource\tactionable\tunreachable_carrier"
    };
    assert!(
        census
            .lines()
            .any(|actual| actual == image_resource_census),
        "missing {image_resource_census}"
    );

    for symbol in [
        "flight_create_compressed_image_data",
        "flight_compressed_image_resource_as_texture_source",
        "flight_create_image_url_origin_context",
    ] {
        assert!(shim.contains(symbol), "missing HashLink primitive {symbol}");
    }
}
