use base64::Engine;
use flight_host_image_codecs::get_image_codecs_host_decode_capabilities;
use flight_host_net::{create_net_host, get_net_host_capability};
use flight_image_codec::DecodedImage;
use flight_image_fetch::*;

use crate::support::*;

fn data_url(png: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
    return format!("data:image/png;base64,{encoded}");
}

mod decode_fetched_image {
    use super::*;

    #[test]
    fn decodes_png_bytes_to_straight_rgba() {
        let codecs = create_test_codecs();
        let decode = get_image_codecs_host_decode_capabilities(&codecs).clone();
        let png = encode_test_png(&codecs);
        let image = block_on(decode_fetched_image(&decode, png, "image/png"));
        assert_eq!((image.width, image.height), (2, 1));
        assert_eq!(&image.data[..], &[255, 0, 0, 255, 0, 0, 255, 128]);
    }

    #[test]
    fn throws_for_mime_types_with_no_decoder() {
        let codecs = create_test_codecs();
        let decode = get_image_codecs_host_decode_capabilities(&codecs).clone();
        let png = encode_test_png(&codecs);
        assert!(throws(|| block_on(decode_fetched_image(
            &decode,
            png,
            "image/gif"
        ))));
    }
}

mod fetch_image_url_bytes {
    use super::*;

    #[test]
    fn reads_base64_png_data_urls() {
        let net = create_net_host(None);
        let codecs = create_test_codecs();
        let png = encode_test_png(&codecs);
        let capability = get_net_host_capability(&net);
        let (bytes, mime) = block_on(fetch_image_url_bytes(capability, &data_url(&png), None));
        assert_eq!((bytes, mime.as_str()), (png, "image/png"));
    }

    #[test]
    fn fetches_http_images_by_content_type_or_signature() {
        let net = create_net_host(None);
        let capability = get_net_host_capability(&net);
        let codecs = create_test_codecs();
        let png = encode_test_png(&codecs);
        let typed = serve_once(png.clone(), Some("image/png; charset=binary"), "200 OK");
        let (bytes, mime) = block_on(fetch_image_url_bytes(capability, &typed, None));
        assert_eq!((bytes, mime.as_str()), (png.clone(), "image/png"));
        let untyped = serve_once(png.clone(), None, "200 OK");
        let (_, mime) = block_on(fetch_image_url_bytes(capability, &untyped, None));
        assert_eq!(mime, "image/png");
    }

    #[test]
    fn throws_for_other_schemes_bad_data_urls_and_failed_requests() {
        let net = create_net_host(None);
        let capability = get_net_host_capability(&net);
        assert!(throws(|| block_on(fetch_image_url_bytes(
            capability,
            "file:///x.png",
            None
        ))));
        let gif = "data:image/gif;base64,R0lG";
        assert!(throws(|| block_on(fetch_image_url_bytes(
            capability, gif, None
        ))));
        let plain = "data:image/png,abc";
        assert!(throws(|| block_on(fetch_image_url_bytes(
            capability, plain, None
        ))));
        let missing = serve_once(Vec::new(), Some("image/png"), "404 Not Found");
        assert!(throws(|| block_on(fetch_image_url_bytes(
            capability, &missing, None
        ))));
        let text = serve_once(b"hello".to_vec(), None, "200 OK");
        assert!(throws(|| block_on(fetch_image_url_bytes(
            capability, &text, None
        ))));
    }
}

mod validate_decoded_image_extent {
    use super::*;

    #[test]
    fn accepts_full_rgba_images_and_throws_for_empty_or_short_ones() {
        let image = DecodedImage {
            data: vec![0; 8].into_boxed_slice(),
            height: 1,
            width: 2,
        };
        assert_eq!(validate_decoded_image_extent(&image), (2, 1));
        let short = DecodedImage {
            data: vec![0; 4].into_boxed_slice(),
            height: 1,
            width: 2,
        };
        assert!(throws(|| validate_decoded_image_extent(&short)));
        let empty = DecodedImage {
            data: Vec::new().into_boxed_slice(),
            height: 0,
            width: 0,
        };
        assert!(throws(|| validate_decoded_image_extent(&empty)));
    }
}
