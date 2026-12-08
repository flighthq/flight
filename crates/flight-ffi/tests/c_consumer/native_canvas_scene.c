#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi native canvas scene: failed line %d: %s\n", __LINE__,          \
              #condition);                                                                       \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

#define WIDTH 48
#define HEIGHT 32

static uint8_t pixels[WIDTH * HEIGHT * 4];

/* Packs the read-back straight-alpha RGBA8 pixel at (x, y) as 0xRRGGBBAA. */
static uint32_t get_pixel(int x, int y) {
  const uint8_t *pixel = &pixels[(y * WIDTH + x) * 4];
  return ((uint32_t)pixel[0] << 24) | ((uint32_t)pixel[1] << 16) | ((uint32_t)pixel[2] << 8) |
         (uint32_t)pixel[3];
}

/* Prepares, draws and reads back one frame of the scene through the canvas renderer. */
static int render_frame(void *state, void *proxies, void *target, FlightNode *root,
                        FlightNativeCanvasHost *host, void *surface) {
  CHECK(flight_prepare_canvas_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_canvas_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_canvas_scene2d(state, proxies, pass, root, NULL);
  flight_end_canvas_render_pass(state, pass);
  uint32_t width = 0;
  uint32_t height = 0;
  CHECK(flight_read_native_canvas_surface_pixels(host, surface, pixels, sizeof(pixels), &width,
                                                 &height));
  CHECK(width == WIDTH && height == HEIGHT);
  return 0;
}

int main(void) {
  static const char scene[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
      "<rect x=\"6\" y=\"4\" width=\"30\" height=\"18\" fill=\"#ff0000\"/>"
      "<rect x=\"24\" y=\"10\" width=\"16\" height=\"14\" fill=\"#00ff00\"/>"
      "</svg>";
  FlightNativeCanvasHost *host = flight_create_native_canvas_host();
  CHECK(host != NULL);
  void *capability = flight_get_native_canvas_host_capability(host);
  CHECK(capability != NULL);
  void *routes = flight_create_canvas_host_surfaces();
  CHECK(routes != NULL);
  void *surface = flight_create_canvas_host_surface(routes, capability, WIDTH, HEIGHT);
  CHECK(surface != NULL);

  /* The canvas state borrows a clone of the lent capability; the host keeps its own. */
  void *options = flight_canvas_scene2d_render_preset();
  CHECK(options != NULL);
  CHECK(!flight_set_canvas_render_state_options_canvas_host(NULL, capability));
  CHECK(!flight_set_canvas_render_state_options_canvas_host(options, (void *)host));
  CHECK(flight_set_canvas_render_state_options_canvas_host(options, capability));
  void *state = flight_create_canvas_render_state(options);
  CHECK(state != NULL);
  flight_register_canvas_host(state, capability);
  flight_enable_canvas_clip(state);
  void *target = flight_create_canvas_screen_render_target(surface);
  CHECK(target != NULL);
  void *proxies = flight_create_canvas_scene_2d_render_proxies();
  CHECK(proxies != NULL);

  FlightNode *root = flight_create_scene2d_from_svg_document(scene, NULL, NULL);
  CHECK(root != NULL);
  FlightNode *red = flight_get_node_child_at(root, 1);
  FlightNode *green = flight_get_node_child_at(root, 2);
  CHECK(red != NULL && green != NULL);

  CHECK(render_frame(state, proxies, target, root, host, surface) == 0);
  CHECK(get_pixel(1, 1) == UINT32_C(0xffffffff));
  CHECK(get_pixel(12, 9) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(18, 9) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(32, 18) == UINT32_C(0x00ff00ff));
  CHECK(get_pixel(38, 23) == UINT32_C(0x00ff00ff));

  /* A circle clip on the red rectangle and a hidden green one reach the next frame. */
  void *circle = flight_create_clip_region_from_circle(18.0, 9.0, 5.0, 0.1);
  CHECK(circle != NULL && flight_set_node2d_clip(red, circle));
  flight_free_clip_region_ref(circle);
  CHECK(flight_set_node2d_visible(green, false));
  flight_invalidate_node_appearance(green);
  CHECK(render_frame(state, proxies, target, root, host, surface) == 0);
  CHECK(get_pixel(18, 9) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(12, 9) == UINT32_C(0xffffffff));
  CHECK(get_pixel(32, 18) == UINT32_C(0xffffffff));
  CHECK(get_pixel(38, 23) == UINT32_C(0xffffffff));

  /* A lent capability is never reclaimed as a box: its free is ignored and it stays usable. */
  flight_free_host_canvas_capability(capability);
  void *second = flight_create_canvas_render_state(options);
  CHECK(second != NULL);
  flight_register_canvas_host(second, capability);
  flight_free_canvas_render_state(second);

  flight_free_node(red);
  flight_free_node(green);
  flight_free_node(root);
  flight_destroy_canvas_render_state(state, proxies);
  flight_free_canvas_scene_2d_render_proxies(proxies);
  flight_free_canvas_render_state(state);
  flight_free_canvas_render_target_ref(target);
  flight_destroy_canvas_host_surface(routes, surface);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_host_surfaces(routes);

  /* A retired capability is refused by the consumers that take it. */
  flight_destroy_native_canvas_host(host);
  CHECK(!flight_set_canvas_render_state_options_canvas_host(options, capability));
  CHECK(flight_create_canvas_texture_resolvers(capability) == NULL);
  flight_free_canvas_render_state_options(options);

  puts("flight-ffi native canvas scene: ok");
  return 0;
}
