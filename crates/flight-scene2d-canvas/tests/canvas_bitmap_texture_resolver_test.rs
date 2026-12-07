use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

use flight_bitmap::create_bitmap;
use flight_scene2d_canvas::*;
use flight_texture::{Texture, TextureSourceRef, create_texture_2d};

use crate::support::*;

mod register_canvas_bitmap_texture_resolver {
    use super::*;

    #[test]
    fn makes_one_image_per_bitmap_version() {
        let canvas = create_test_canvas(1.0, 1.0);
        let made = Arc::new(AtomicUsize::new(0));
        let capability = create_test_bitmap_image_capability(&canvas, made.clone());
        register_canvas_bitmap_texture_resolver(capability, &canvas.resolvers);
        let bitmap = Arc::new(RwLock::new(create_bitmap(1, 1, Some(0x00ff00ff))));
        let source: TextureSourceRef = bitmap.clone();
        let mut texture = create_texture_2d();
        texture.source = Some(source);
        let texture = Texture::Texture2D(texture);
        let first = resolve_canvas_texture(&canvas.resolvers, &texture).unwrap();
        let second = resolve_canvas_texture(&canvas.resolvers, &texture).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(made.load(Ordering::SeqCst), 1);
        bitmap.write().unwrap().version += 1;
        let third = resolve_canvas_texture(&canvas.resolvers, &texture).unwrap();
        assert!(!Arc::ptr_eq(&first, &third));
        assert_eq!(made.load(Ordering::SeqCst), 2);
        get_test_context(&canvas).draw_image(&third, 0.0, 0.0);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 255, 0, 255]);
    }
}
