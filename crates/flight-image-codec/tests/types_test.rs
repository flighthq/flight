//! flight-compiler: rust-only
use std::sync::Arc;

use flight_image_codec::contract::*;

mod host_image_decode_capabilities {
    use super::*;

    #[test]
    fn clones_share_each_filled_slot_closure_and_keep_absent_slots_absent() {
        let decode: Arc<
            dyn Fn(Vec<u8>, Option<ImageDecodeOptions>) -> ImageDecodeFuture + Send + Sync,
        > = Arc::new(|_, _| -> ImageDecodeFuture {
            return Box::pin(async {
                return DecodedImage {
                    data: Box::new([]),
                    height: 0,
                    width: 0,
                };
            });
        });
        let original = HostImageDecodeCapabilities {
            png: Some(HostImageDecodeFormatCapability {
                decode: decode.clone(),
            }),
            ..Default::default()
        };
        let cloned = original.clone();
        assert!(Arc::ptr_eq(&cloned.png.as_ref().unwrap().decode, &decode));
        assert!(cloned.jpeg.is_none());
    }
}

mod host_image_encode_capabilities {
    use super::*;

    #[test]
    fn clones_share_each_filled_slot_closure_and_keep_absent_slots_absent() {
        let encode: Arc<
            dyn Fn(DecodedImage, Option<ImageEncodeOptions>) -> ImageEncodeFuture + Send + Sync,
        > = Arc::new(|_, _| -> ImageEncodeFuture {
            return Box::pin(async {
                return Box::from([]);
            });
        });
        let original = HostImageEncodeCapabilities {
            jpeg: Some(HostImageEncodeFormatCapability {
                encode: encode.clone(),
            }),
            ..Default::default()
        };
        let cloned = original.clone();
        assert!(Arc::ptr_eq(&cloned.jpeg.as_ref().unwrap().encode, &encode));
        assert!(cloned.png.is_none());
    }
}
