/* A raster shape lands on whole pixels, from strict C on a real GL window.
 *
 * A 20x10 red rectangle shape is drawn by the GL raster shape renderer through the canvas shape
 * rasterizer, on a node translated to (10.5, 4.5). The raster's origin snaps to whole display pixels,
 * (11, 5), so red covers exactly columns 11..30 and rows 5..14 with crisp edges: column 10 and row 4 are
 * background, and column 30 and row 14 are red. Without the snap the quad sits at 10.5 and its columns
 * shift to 10..29. The caller-chosen raster scale then reaches the shape through the generated accessors:
 * a fixed scale of 3 rasterizes once at 3x and draws the same crisp rectangle. Under the screen mode (2)
 * a shape rasterizes at its on-screen scale on each axis: a red and a green 10x10 square side by side,
 * scaled 1.5x by 2x at whole-pixel (10, 4), cover columns 10..24 red and 25..39 green over rows 4..23, and
 * the red/green boundary is exact. The display-ratio raster stretched by the same transform would blend
 * the two colours across that boundary.
 */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define WIDTH 48
#define HEIGHT 32

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static unsigned char frame[WIDTH * HEIGHT * 4];

/* The default framebuffer reads bottom-up, so row y of the window is row height - 1 - y. */
static const unsigned char *pixel_at(int x, int y) {
  return frame + ((HEIGHT - 1 - y) * WIDTH + x) * 4;
}

static bool is_red(int x, int y) {
  const unsigned char *pixel = pixel_at(x, y);
  return pixel[0] == 255 && pixel[1] == 0 && pixel[2] == 0;
}

static bool is_green(int x, int y) {
  const unsigned char *pixel = pixel_at(x, y);
  return pixel[0] == 0 && pixel[1] == 255 && pixel[2] == 0;
}

static bool is_blue(int x, int y) {
  const unsigned char *pixel = pixel_at(x, y);
  return pixel[0] == 0 && pixel[1] == 0 && pixel[2] == 255;
}

/* Draws root into a blue target and reads it back into frame. */
static int draw_frame(FlightSdlGlHost *host, void *state, FlightNode *root) {
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(target != NULL && proxies != NULL && blue != NULL);
  CHECK(flight_clear_gl_render_target(target, blue));
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  flight_free_render_target_clear(blue);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_gl_screen_render_target(target);
  return 0;
}

/* The screen-mode pair: red columns 10..24, green 25..39, rows 4..23, an exact boundary, blue around. */
static int check_screen_scaled(FlightSdlGlHost *host, void *state, FlightNode *root) {
  CHECK(draw_frame(host, state, root) == 0);
  for (int y = 5; y <= 22; y += 17) {
    if (!is_blue(9, y) || !is_red(10, y) || !is_red(24, y) || !is_green(25, y) || !is_green(39, y) ||
        !is_blue(40, y)) {
      const unsigned char *a = pixel_at(24, y);
      const unsigned char *b = pixel_at(25, y);
      fprintf(stderr, "screen row %d: x24=%u,%u,%u x25=%u,%u,%u\n", y, a[0], a[1], a[2], b[0], b[1], b[2]);
      return 1;
    }
  }
  CHECK(is_blue(15, 3) && is_red(15, 4) && is_red(15, 23) && is_blue(15, 24));
  return 0;
}

static int draw_and_check(FlightSdlGlHost *host, void *state, FlightNode *root) {
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(target != NULL && proxies != NULL && blue != NULL);
  CHECK(flight_clear_gl_render_target(target, blue));
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  for (int y = 6; y <= 13; y += 7) {
    if (!is_blue(10, y) || !is_red(11, y) || !is_red(30, y) || !is_blue(31, y)) {
      const unsigned char *a = pixel_at(10, y);
      const unsigned char *b = pixel_at(30, y);
      fprintf(stderr, "row %d: x10=%u,%u,%u x30=%u,%u,%u\n", y, a[0], a[1], a[2], b[0], b[1], b[2]);
      return 1;
    }
  }
  CHECK(is_blue(20, 4) && is_red(20, 5) && is_red(20, 14) && is_blue(20, 15));
  flight_free_render_target_clear(blue);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_gl_screen_render_target(target);
  return 0;
}

int main(void) {
  void *options = flight_create_sdl_host_options("flight-ffi gl raster shape", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL GL host failed: %s\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 1;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  FlightNativeCanvasHost *canvas_host = flight_create_native_canvas_host();
  FlightWgpuImageHost *image_host = flight_create_wgpu_image_host();
  CHECK(canvas_host != NULL && image_host != NULL);
  void *canvas = flight_get_native_canvas_host_capability(canvas_host);
  void *images = flight_get_wgpu_image_host_capability(image_host);
  FlightGlCanvasImageHost *canvas_images = flight_create_gl_canvas_image_host(canvas, images);
  CHECK(canvas != NULL && images != NULL && canvas_images != NULL);
  void *state_options = flight_gl_scene2d_render_preset();
  CHECK(state_options != NULL);
  CHECK(flight_set_gl_render_state_options_canvas_image_host(
      state_options, canvas, flight_get_gl_canvas_image_host_capability(canvas_images)));
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);
  flight_register_gl_standard_material(state);
  void *resolvers = flight_create_canvas_texture_resolvers(canvas);
  CHECK(resolvers != NULL);
  void *rasterizer = flight_create_gl_canvas_shape_rasterizer(resolvers);
  CHECK(rasterizer != NULL);
  flight_register_gl_shape_rasterizer(state, rasterizer);
  flight_register_standard_gl_canvas_shape_commands(state);
  flight_free_gl_render_state_shape_rasterizer(rasterizer);
  flight_free_canvas_texture_resolvers_arc(resolvers);

  FlightNode *root = flight_create_display_object();
  FlightNode *shape = flight_create_shape();
  CHECK(root != NULL && shape != NULL);
  flight_register_default_shape_bounds_commands(flight_get_shape_bounds_state(shape));
  flight_append_shape_begin_fill(shape, UINT32_C(0xff0000ff), 1.0);
  flight_append_shape_rectangle(shape, 0.0, 0.0, 20.0, 10.0);
  flight_append_shape_end_fill(shape);
  CHECK(flight_set_node2d_x(shape, 10.5) && flight_set_node2d_y(shape, 4.5));
  flight_free_node(flight_add_node_child(root, shape));

  /* Pin the raster strategy for the shape kind, replacing the preset's tessellating renderer. */
  const FlightBuiltinGlNodeRenderer *raster_renderer = flight_get_gl_raster_shape_renderer();
  CHECK(raster_renderer != NULL);
  char *shape_kind = flight_get_node_kind(shape);
  CHECK(shape_kind != NULL);
  flight_register_gl_node_renderer(state, shape_kind, raster_renderer);
  flight_free_string(shape_kind);

  CHECK(draw_and_check(host, state, root) == 0);

  /* A caller-chosen fixed raster scale reaches the shape through the generated accessors. */
  CHECK(flight_get_shape_raster_scale_mode(shape) == 0u);
  CHECK(flight_get_shape_raster_scale(shape) == 1.0);
  CHECK(flight_set_shape_raster_scale_mode(shape, 1u));
  CHECK(flight_set_shape_raster_scale(shape, 3.0));
  CHECK(flight_get_shape_raster_scale_mode(shape) == 1u);
  CHECK(flight_get_shape_raster_scale(shape) == 3.0);
  CHECK(!flight_set_shape_raster_scale_mode(shape, 7u));
  CHECK(!flight_set_shape_raster_scale(root, 2.0));
  CHECK(draw_and_check(host, state, root) == 0);

  /* Screen mode rasterizes at the node's on-screen scale on each axis. */
  FlightNode *screen_root = flight_create_display_object();
  FlightNode *pair = flight_create_shape();
  CHECK(screen_root != NULL && pair != NULL);
  flight_register_default_shape_bounds_commands(flight_get_shape_bounds_state(pair));
  flight_append_shape_begin_fill(pair, UINT32_C(0xff0000ff), 1.0);
  flight_append_shape_rectangle(pair, 0.0, 0.0, 10.0, 10.0);
  flight_append_shape_end_fill(pair);
  flight_append_shape_begin_fill(pair, UINT32_C(0x00ff00ff), 1.0);
  flight_append_shape_rectangle(pair, 10.0, 0.0, 10.0, 10.0);
  flight_append_shape_end_fill(pair);
  CHECK(flight_set_shape_raster_scale_mode(pair, 2u));
  CHECK(flight_get_shape_raster_scale_mode(pair) == 2u);
  CHECK(flight_set_node2d_x(pair, 10.0) && flight_set_node2d_y(pair, 4.0));
  CHECK(flight_set_node2d_scale_x(pair, 1.5) && flight_set_node2d_scale_y(pair, 2.0));
  flight_free_node(flight_add_node_child(screen_root, pair));
  CHECK(check_screen_scaled(host, state, screen_root) == 0);
  flight_free_node(pair);
  flight_free_node(screen_root);

  flight_free_node(shape);
  flight_free_node(root);
  flight_free_gl_render_state(state);
  flight_destroy_gl_canvas_image_host(canvas_images);
  flight_destroy_wgpu_image_host(image_host);
  flight_destroy_native_canvas_host(canvas_host);
  flight_destroy_sdl_host(host);
  printf("flight-ffi gl raster shape: ok\n");
  return 0;
}
