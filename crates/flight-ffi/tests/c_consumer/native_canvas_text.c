#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi native canvas text: failed line %d: %s\n", __LINE__,           \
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

int main(int argc, char **argv) {
  CHECK(argc == 2);
  size_t font_length = 0;
  uint8_t *font = read_file(argv[1], &font_length);
  CHECK(font != NULL);

  /* The generated font maps 'A' to a filled square 700 units wide on a 1000-unit em. */
  FlightTextHost *text_host = flight_create_text_host(NULL);
  CHECK(text_host != NULL);
  CHECK(flight_load_font_bytes_with_text_host(text_host, "square", font, font_length, NULL));
  free(font);

  CHECK(flight_create_native_canvas_host_with_text_host(NULL) == NULL);
  CHECK(flight_create_native_canvas_host_with_text_host((void *)((uintptr_t)text_host + 2)) ==
        NULL);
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

  FlightNode *label = flight_create_text_label(NULL);
  CHECK(label != NULL);
  CHECK(flight_set_node2d_x(label, 5.0) && flight_set_node2d_y(label, 6.0));
  void *format = flight_get_text_label_format(label);
  CHECK(format != NULL);
  CHECK(flight_set_text_format_font(format, "square"));
  CHECK(flight_set_text_format_size(format, 20.0f));
  CHECK(flight_set_text_format_color(format, UINT32_C(0xff0000ff)));
  flight_free_text_format_ref(format);
  flight_set_text_label_string(label, "A");

  /* The glyph's square fills in the label's color; the label's left margin stays clear. The 14px
     square starts at x 7 (node x 5 plus the 2px gutter), so x 21 is clear. Without a layout context
     the line's ascent approximates the size, 20px, and the square's top sits below row 8. */
  CHECK(render_frame(state, proxies, target, label, host, surface) == 0);
  CHECK(get_pixel(9, 12) == UINT32_C(0xff0000ff));
  CHECK(get_pixel(5, 12) == UINT32_C(0x00000000));
  CHECK(get_pixel(21, 12) == UINT32_C(0x00000000));
  CHECK(get_pixel(9, 8) == UINT32_C(0x00000000));

  /* Letter spacing is drawn once: 'A' advances 12px and inks 14px, so 4px of tracking starts the
     second square at x 23, leaving x 22 clear between them. */
  format = flight_get_text_label_format(label);
  CHECK(format != NULL);
  CHECK(flight_set_text_format_letter_spacing(format, 4.0f));
  flight_set_text_label_string(label, "AA");
  CHECK(render_frame(state, proxies, target, label, host, surface) == 0);
  CHECK(get_pixel(22, 12) == UINT32_C(0x00000000));
  CHECK(get_pixel(30, 12) == UINT32_C(0xff0000ff));
  CHECK(flight_clear_text_format_letter_spacing(format));

  /* The loaded family has no bold face, so bold is synthesized from the regular one: at 20px the
     square spreads one pixel right, filling x 21. */
  CHECK(flight_set_text_format_bold(format, true));
  flight_set_text_label_string(label, "A");
  CHECK(render_frame(state, proxies, target, label, host, surface) == 0);
  CHECK(get_pixel(21, 12) == UINT32_C(0xff0000ff));
  CHECK(flight_set_text_format_bold(format, false));
  flight_free_text_format_ref(format);

  /* A label bound to a layout context carrying this text host takes the font's own ascender, 800 of
     1000 units (16px), for its line: the square rises above row 8. */
  void *layout_context = flight_create_text_layout_context_with_text_host(text_host);
  CHECK(layout_context != NULL);
  CHECK(flight_create_text_layout_context_with_text_host(NULL) == NULL);
  FlightNode *measured = flight_create_text_label(layout_context);
  CHECK(measured != NULL);
  CHECK(flight_set_node2d_x(measured, 5.0) && flight_set_node2d_y(measured, 6.0));
  format = flight_get_text_label_format(measured);
  CHECK(format != NULL);
  CHECK(flight_set_text_format_font(format, "square"));
  CHECK(flight_set_text_format_size(format, 20.0f));
  CHECK(flight_set_text_format_color(format, UINT32_C(0xff0000ff)));
  flight_free_text_format_ref(format);
  flight_set_text_label_string(measured, "A");
  CHECK(render_frame(state, proxies, target, measured, host, surface) == 0);
  CHECK(get_pixel(9, 8) == UINT32_C(0xff0000ff));
  flight_free_node(measured);
  flight_free_text_layout_context_ref(layout_context);

  /* Once the text host is disposed the canvas host still draws, but text draws nothing. */
  flight_dispose_text_host(text_host);
  flight_set_text_label_string(label, "AA");
  CHECK(render_frame(state, proxies, target, label, host, surface) == 0);
  CHECK(get_pixel(9, 12) == UINT32_C(0x00000000));

  flight_free_node(label);
  flight_destroy_canvas_render_state(state, proxies);
  flight_free_canvas_scene_2d_render_proxies(proxies);
  flight_free_canvas_render_state(state);
  flight_free_canvas_render_state_options(options);
  flight_free_canvas_render_target_ref(target);
  flight_destroy_canvas_host_surface(routes, surface);
  flight_free_canvas_surface_ref(surface);
  flight_free_canvas_host_surfaces(routes);
  flight_destroy_native_canvas_host(host);

  puts("flight-ffi native canvas text: ok");
  return 0;
}
