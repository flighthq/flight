#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi native canvas rich text: failed line %d: %s\n", __LINE__,           \
              #condition);                                                                       \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

#define WIDTH 40
#define HEIGHT 36

static uint8_t pixels[WIDTH * HEIGHT * 4];

/* Packs the read-back straight-alpha RGBA8 pixel at (x, y) as 0xRRGGBBAA. */
static uint32_t get_pixel(int x, int y) {
  const uint8_t *pixel = &pixels[(y * WIDTH + x) * 4];
  return ((uint32_t)pixel[0] << 24) | ((uint32_t)pixel[1] << 16) | ((uint32_t)pixel[2] << 8) |
         (uint32_t)pixel[3];
}

/* Reads the whole file at path into a malloc'd buffer; NULL on failure. */
static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL) {
    return NULL;
  }
  uint8_t *bytes = NULL;
  if (fseek(file, 0, SEEK_END) == 0) {
    long size = ftell(file);
    if (size > 0 && fseek(file, 0, SEEK_SET) == 0) {
      bytes = malloc((size_t)size);
      if (bytes != NULL && fread(bytes, 1, (size_t)size, file) != (size_t)size) {
        free(bytes);
        bytes = NULL;
      }
      *length = (size_t)size;
    }
  }
  fclose(file);
  return bytes;
}

/* Prepares, clears to transparent, draws and reads back one frame through the canvas renderer. */
static int render_frame(void *state, void *proxies, void *target, FlightNode *root,
                        FlightNativeCanvasHost *host, void *surface) {
  CHECK(flight_prepare_canvas_scene_2d_render(state, proxies, root));
  void *clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 0.0f);
  CHECK(clear != NULL);
  void *pass = flight_begin_canvas_render_pass(state, target, clear);
  flight_free_render_target_clear(clear);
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

/* A caller-owned native Canvas surface renders rich text through the public scene path, from strict C.
 *
 * The caller creates a native canvas host over a text host, takes a surface from it, and wraps that
 * surface as the screen target: Flight draws into it and the caller keeps it. A RichText node bound to
 * a layout context over the same text host sets "AA" in the generated square font at size 20, red by
 * default with the second glyph formatted green. Each 'A' advances 12px and inks a 14px square, so the
 * first square starts at x 7 (node x 5 plus the 2px gutter) and the second at x 19, drawn over the
 * first's last columns. The read-back pixels show both runs in their own colours.
 */
int main(int argc, char **argv) {
  CHECK(argc == 2);
  size_t font_length = 0;
  uint8_t *font = read_file(argv[1], &font_length);
  CHECK(font != NULL);
  FlightTextHost *text_host = flight_create_text_host(NULL);
  CHECK(text_host != NULL);
  CHECK(flight_load_font_bytes_with_text_host(text_host, "square", font, font_length, NULL));
  free(font);

  FlightNativeCanvasHost *host = flight_create_native_canvas_host_with_text_host(text_host);
  CHECK(host != NULL);
  void *capability = flight_get_native_canvas_host_capability(host);
  CHECK(capability != NULL);
  void *routes = flight_create_canvas_host_surfaces();
  CHECK(routes != NULL);
  void *surface = flight_create_canvas_host_surface(routes, capability, WIDTH, HEIGHT);
  CHECK(surface != NULL);

  void *options = flight_canvas_scene2d_render_preset();
  CHECK(options != NULL);
  CHECK(flight_set_canvas_render_state_options_canvas_host(options, capability));
  void *state = flight_create_canvas_render_state(options);
  CHECK(state != NULL);
  void *target = flight_create_canvas_screen_render_target(surface);
  CHECK(target != NULL);
  void *proxies = flight_create_canvas_scene_2d_render_proxies();
  CHECK(proxies != NULL);

  void *layout_context = flight_create_text_layout_context_with_text_host(text_host);
  CHECK(layout_context != NULL);
  FlightNode *field = flight_create_rich_text(layout_context);
  CHECK(field != NULL);
  CHECK(flight_set_node2d_x(field, 5.0) && flight_set_node2d_y(field, 6.0));
  void *format = flight_get_rich_text_default_text_format(field);
  CHECK(format != NULL);
  CHECK(flight_set_text_format_font(format, "square"));
  CHECK(flight_set_text_format_size(format, 20.0f));
  CHECK(flight_set_text_format_color(format, UINT32_C(0xff0000ff)));
  flight_set_rich_text_default_text_format(field, format);
  flight_free_text_format_ref(format);
  flight_set_rich_text_string(field, "AA");
  void *green = flight_create_text_format();
  CHECK(green != NULL);
  CHECK(flight_set_text_format_color(green, UINT32_C(0x00ff00ff)));
  flight_set_rich_text_format_range(field, green, 1, 2);
  flight_free_text_format_ref(green);

#ifdef FLIGHT_HOST_WINIT
  /* Direct drawing uses field-local coordinates and preserves the caller's background. */
  CHECK(flight_get_rich_text_text_width(field) == 24.0);
  pixels[3] = 255;
  CHECK(!flight_draw_canvas_rich_text_into_pixels(pixels, sizeof(pixels) - 1, WIDTH, HEIGHT,
                                                  capability, field));
  CHECK(get_pixel(4, 6) == 0);
  CHECK(flight_draw_canvas_rich_text_into_pixels(pixels, sizeof(pixels), WIDTH, HEIGHT,
                                                 capability, field));
  CHECK(get_pixel(0, 0) == UINT32_C(0x000000ff));
  CHECK(get_pixel(4, 6) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(22, 6) == UINT32_C(0x00ff00ff));
#endif

  CHECK(render_frame(state, proxies, target, field, host, surface) == 0);
  CHECK(get_pixel(9, 12) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(27, 12) == UINT32_C(0x00ff00ff));
  CHECK(get_pixel(5, 12) == UINT32_C(0x00000000));
  CHECK(get_pixel(35, 12) == UINT32_C(0x00000000));

  flight_free_node(field);
  flight_free_text_layout_context_ref(layout_context);
  flight_destroy_canvas_render_state(state, proxies);
  flight_free_canvas_scene_2d_render_proxies(proxies);
  flight_free_canvas_render_state(state);
  flight_free_canvas_render_state_options(options);
  flight_free_canvas_render_target_ref(target);
  flight_destroy_canvas_host_surface(routes, surface);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_host_surfaces(routes);
  flight_destroy_native_canvas_host(host);
  flight_dispose_text_host(text_host);

#ifdef FLIGHT_HOST_WINIT
  puts("flight-ffi winit rich text pixels: ok");
#else
  puts("flight-ffi native canvas rich text: ok");
#endif
  return 0;
}
