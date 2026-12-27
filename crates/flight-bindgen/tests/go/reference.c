// Pixel oracle for the Go consumer. Write packed RGBA values in little-endian order.
#include "flight_ffi.h"
#include <assert.h>
#include <stdio.h>

int main(void) {
  FlightNode *root = flight_create_node2d("container");
  FlightNode *sprite = flight_create_sprite();
  FlightNode *shape = flight_create_shape();
  FlightNode *text = flight_create_native_text();
  void *bitmap = flight_create_bitmap(2, 2, 0xff00ffff);
  void *source = flight_bitmap_as_texture_source(bitmap);
  void *options = flight_create_create_texture_2d_options();
  void *spec = flight_create_create_texture_options_from_texture_2d(options);
  void *texture = flight_create_texture(spec);
  flight_set_texture_source__texture(texture, source);
  assert(flight_set_sprite_texture(sprite, texture));
  flight_append_shape_begin_fill(shape, 0xff3300ff);
  flight_append_shape_rectangle(shape, 0, 0, 8, 8);
  flight_append_shape_end_fill(shape);
  flight_free_node(flight_add_node_child(root, sprite));
  flight_free_node(flight_add_node_child(root, text));
  flight_free_node(flight_add_node_child(root, shape));
  flight_set_node2d_x(sprite, 10);
  flight_set_node2d_alpha(sprite, .5f);
  flight_set_node2d_visible(sprite, false);
  flight_set_node2d_blend_mode(sprite, 1, true);
  flight_set_node_name(sprite, "飛行");

  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  assert(host);
  void *target = flight_create_headless_host_render_target(host, 16, 16);
  void *state = flight_create_wgpu_render_state(flight_get_headless_host_wgpu_device(host), NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);
  void *clear = flight_create_render_target_clear_color(0, 0, 0, 1);
  flight_begin_wgpu_frame(state);
  assert(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
  assert(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  assert(flight_end_wgpu_render_pass(pass));
  flight_submit_wgpu_frame(state);
  void *result = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  assert(result);
  for (unsigned i = 0; i < 256; ++i) {
    uint32_t pixel = flight_get_bitmap_pixel(result, i % 16, i / 16);
    for (unsigned shift = 0; shift < 32; shift += 8)
      putchar((pixel >> shift) & 255);
  }
  flight_free_bitmap_ref(result);
  flight_free_wgpu_render_pass_handle(pass);
  flight_free_render_target_clear(clear);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_destroy_headless_host(host);
  flight_free_texture_ref(texture);
  flight_free_create_texture_options(spec);
  flight_free_create_texture2_doptions(options);
  flight_free_texture_source_ref(source);
  flight_free_bitmap_ref(bitmap);
  flight_free_node(text);
  flight_free_node(shape);
  flight_free_node(sprite);
  flight_free_node(root);
  return ferror(stdout);
}
