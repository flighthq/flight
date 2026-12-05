//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_render_gl::GlExternalImageSource;

use crate::gl_test_helper::{calls_named, last_call, make_gl};

struct TestExternalImageSource {
    frame: Mutex<Option<(u32, u32, Vec<u8>)>>,
}

impl TestExternalImageSource {
    fn new(frame: Option<(u32, u32, Vec<u8>)>) -> Self {
        return Self {
            frame: Mutex::new(frame),
        };
    }
}

impl GlExternalImageSource for TestExternalImageSource {
    fn with_current_rgba8_frame(&self, visitor: &mut dyn FnMut(u32, u32, &[u8])) -> bool {
        let frame = self.frame.lock().unwrap();
        let Some((width, height, pixels)) = frame.as_ref() else {
            return false;
        };
        visitor(*width, *height, pixels);
        return true;
    }
}

mod create_gl_external_host_image_source {
    use super::*;
    use flight_render_gl::create_gl_external_host_image_source;

    #[test]
    fn preserves_provider_identity_and_the_dynamic_source_payload() {
        let provider: flight_host::ProviderRef = Arc::new(());
        let external: Arc<dyn GlExternalImageSource> =
            Arc::new(TestExternalImageSource::new(None));
        let source = create_gl_external_host_image_source(provider.clone(), external.clone());

        assert!(Arc::ptr_eq(&source.provider, &provider));
        let carried = source
            .handle
            .downcast_ref::<Arc<dyn GlExternalImageSource>>()
            .unwrap();
        assert!(Arc::ptr_eq(carried, &external));
    }
}

mod try_upload_gl_external_image_source {
    use super::*;
    use flight_render_gl::try_upload_gl_external_image_source;

    #[test]
    fn consumes_valid_pixels_inside_the_visit_and_applies_requested_premultiplication() {
        let gl = make_gl();
        let source = TestExternalImageSource::new(Some((
            2,
            1,
            vec![200, 100, 50, 128, 10, 20, 30, 255],
        )));

        assert!(try_upload_gl_external_image_source(
            &gl,
            glow::TEXTURE_2D,
            &source,
            true,
            Some(glow::SRGB8_ALPHA8),
        ));
        let call = last_call("tex_image_2d");
        assert_eq!(call.integers[2], i64::from(glow::SRGB8_ALPHA8));
        assert_eq!(call.bytes, vec![100, 50, 25, 128, 10, 20, 30, 255]);
    }

    #[test]
    fn refuses_missing_zero_extent_and_inexact_frames_without_uploading() {
        for frame in [
            None,
            Some((0, 1, Vec::new())),
            Some((1, 1, vec![1, 2, 3])),
            Some((1, 1, vec![1, 2, 3, 4, 5])),
        ] {
            let gl = make_gl();
            let source = TestExternalImageSource::new(frame);
            assert!(!try_upload_gl_external_image_source(
                &gl,
                glow::TEXTURE_2D,
                &source,
                false,
                None,
            ));
            assert_eq!(calls_named("tex_image_2d"), 0);
        }
    }
}
