//! flight-compiler: target-native

//! A pooled render texture shown by a scene sprite on a real adapter. A sprite holds a generic
//! `Texture`, so the caller wraps a copy of the leased `RenderTexture`. The copy is a new entity
//! that shares the lease's `RenderTarget` source, and the sprite must sample the content rendered
//! into that source, not a missing or stale entry.

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_host_headless::*;
use flight_node::{NodeRef, Transform2DNode, add_node_child};
use flight_render::{
    RenderProxies2D, RenderTargetClear, RenderTargetDescriptor, RenderTargetFormat, RenderTexture,
    prepare_scene_2d_render,
};
use flight_render_wgpu::*;
use flight_scene2d::{create_display_object, create_sprite};
use flight_scene2d_wgpu::contract::*;
use flight_texture::Texture;

use crate::support::*;

const SIZE: u32 = 8;
const LEASE: u32 = 4;
const AT: u32 = 2;
const BLUE: u32 = 0x0000ffff;
const GREEN: u32 = 0x00ff00ff;
const RED: u32 = 0xff0000ff;

fn clear_to(color: u32) -> RenderTargetClear {
    let [red, green, blue, alpha] = color.to_be_bytes();
    return RenderTargetClear {
        color: Some([
            f32::from(red) / 255.0,
            f32::from(green) / 255.0,
            f32::from(blue) / 255.0,
            f32::from(alpha) / 255.0,
        ]),
        colors: None,
        depth: Some(1.0),
        stencil: None,
    };
}

// The lease's content shown on a blue frame by a sprite at (AT, AT) and natural size, read back as
// packed RGBA.
fn draw_frame(
    host: &HeadlessHost,
    state: &mut WgpuRenderState,
    render_texture: &Ref<RenderTexture>,
) -> Vec<u32> {
    let sprite = create_sprite();
    {
        let mut guard = sprite.write().unwrap();
        *guard.transform2d_mut().x = f64::from(AT);
        *guard.transform2d_mut().y = f64::from(AT);
        let copy = render_texture.read().unwrap().clone();
        guard.data.texture = Some(Arc::new(RwLock::new(Texture::Texture2D(copy))));
    }
    let root: NodeRef = create_display_object();
    let node: NodeRef = sprite;
    add_node_child(&root, &node);
    let target = create_headless_host_render_target(host, SIZE, SIZE).unwrap();
    let WgpuRenderTarget::Screen(screen) = &target else {
        panic!("a headless render target is a screen target");
    };
    let screen = screen.clone();
    let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
    prepare_scene_2d_render(state, &mut proxies, &root);
    let mut pass = begin_wgpu_render_pass(state, &target, Some(&clear_to(BLUE)));
    render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);
    end_wgpu_render_pass(pass);
    submit_wgpu_frame(state);
    let frame = create_bitmap_from_headless_screen_render_target(&screen, Some(10_000)).unwrap();
    return frame
        .data
        .chunks(4)
        .map(|pixel| u32::from_be_bytes([pixel[0], pixel[1], pixel[2], pixel[3]]))
        .collect();
}

// Every pixel inside the sprite's square is `inside`; every other pixel is the blue clear.
fn assert_square(frame: &[u32], inside: u32) {
    for (index, pixel) in frame.iter().enumerate() {
        let (x, y) = (index as u32 % SIZE, index as u32 / SIZE);
        let covered = (AT..AT + LEASE).contains(&x) && (AT..AT + LEASE).contains(&y);
        let expected = if covered { inside } else { BLUE };
        assert_eq!(
            *pixel, expected,
            "pixel {x},{y} is {pixel:08x}, expected {expected:08x}"
        );
    }
}

fn lease(state: &WgpuRenderState, pool: &mut WgpuRenderTexturePool) -> Ref<RenderTexture> {
    return acquire_wgpu_render_texture(
        state,
        pool,
        &RenderTargetDescriptor {
            width: f64::from(LEASE),
            height: f64::from(LEASE),
            format: Some(RenderTargetFormat::Rgba8),
            color_attachments: None,
            color_formats: None,
            sample_count: None,
            depth: None,
            color_space: None,
        },
    );
}

fn render_state(host: &HeadlessHost) -> WgpuRenderState {
    let mut state = create_known_scene_render_state(get_headless_host_wgpu_device(host).unwrap());
    register_wgpu_render_texture_resolver(&mut state);
    return state;
}

mod render_into_wgpu_render_texture {
    use super::*;

    #[test]
    fn a_sprite_shows_a_pooled_render_texture_cleared_to_plain_red() {
        let test = "a_sprite_shows_a_pooled_render_texture_cleared_to_plain_red";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let mut state = render_state(&host);
        let mut pool = create_wgpu_render_texture_pool();
        let render_texture = lease(&state, &mut pool);
        render_into_wgpu_render_texture(
            &mut state,
            &mut render_texture.write().unwrap(),
            |_| {},
            &clear_to(RED),
        );
        assert!(is_wgpu_render_texture_ready(
            &mut state,
            &render_texture.read().unwrap()
        ));
        assert_square(&draw_frame(&host, &mut state, &render_texture), RED);
        destroy_wgpu_render_texture_pool(&mut state, &mut pool);
    }

    #[test]
    fn a_sprite_follows_the_lease_when_it_is_rendered_again() {
        let test = "a_sprite_follows_the_lease_when_it_is_rendered_again";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let mut state = render_state(&host);
        let mut pool = create_wgpu_render_texture_pool();
        let render_texture = lease(&state, &mut pool);
        render_into_wgpu_render_texture(
            &mut state,
            &mut render_texture.write().unwrap(),
            |_| {},
            &clear_to(RED),
        );
        assert_square(&draw_frame(&host, &mut state, &render_texture), RED);

        // A scene drawn into the lease: a green bitmap sprite covering it, over a red clear.
        render_into_wgpu_render_texture(
            &mut state,
            &mut render_texture.write().unwrap(),
            |pass| {
                let root: NodeRef = create_display_object();
                let sprite = create_sprite();
                sprite.write().unwrap().data.texture =
                    Some(create_test_solid_texture(GREEN, LEASE, LEASE));
                let node: NodeRef = sprite;
                add_node_child(&root, &node);
                let mut proxies: RenderProxies2D<WgpuRenderState> = test_default();
                prepare_scene_2d_render(&mut *pass.state, &mut proxies, &root);
                render_wgpu_scene2d(pass, &mut proxies, &root, None);
            },
            &clear_to(RED),
        );
        assert_square(&draw_frame(&host, &mut state, &render_texture), GREEN);

        // A released lease has no content to show; the sprite draws nothing over the clear.
        release_wgpu_render_texture(&state, &mut pool, &render_texture);
        assert_square(&draw_frame(&host, &mut state, &render_texture), BLUE);
        destroy_wgpu_render_texture_pool(&mut state, &mut pool);
    }
}
