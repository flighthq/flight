/* A rich text node and a gradient-filled shape on the SDL GL host. Both draw into native canvas
 * surfaces: the rich text through the canvas host's text-host glyphs, the gradient through the
 * canvas shape rasterizer. The GL canvas image host lends those surfaces to the renderer as live
 * external images, and the frame reads back the glyph in its colour and the gradient's ends. */

#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi SDL GL canvas: failed line %d: %s\n", __LINE__, #condition);   \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

#define WIDTH 48
#define HEIGHT 32

static unsigned char frame[WIDTH * HEIGHT * 4];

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

/* The default framebuffer reads bottom-up, so row y of the window is row HEIGHT - 1 - y. */
static const unsigned char *pixel_at(int x, int y) {
  return frame + ((HEIGHT - 1 - y) * WIDTH + x) * 4;
}

/* Prepares, draws and reads back one frame of root. */
static int render_frame(FlightSdlGlHost *host, void *state, void *target, FlightNode *root) {
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  CHECK(proxies != NULL);
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  flight_free_gl_scene_2d_render_proxies(proxies);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof(frame)));
  return 0;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  size_t font_length = 0;
  uint8_t *font = read_file(argv[1], &font_length);
  CHECK(font != NULL);

  void *host_options = flight_create_sdl_host_options("flight-ffi sdl gl canvas", WIDTH, HEIGHT,
                                                      true);
  CHECK(host_options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(host_options);
  flight_free_sdl_host_options(host_options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "flight-ffi SDL GL canvas: no SDL GL host: %s\n", reason);
    flight_free_string(reason);
    free(font);
    return 1;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  /* The generated font maps 'A' to a filled square; the canvas host draws it through the text
   * host's glyph rasterizer. */
  FlightTextHost *text_host = flight_create_text_host(NULL);
  CHECK(text_host != NULL);
  CHECK(flight_load_font_bytes_with_text_host(text_host, "square", font, font_length, NULL));
  free(font);
  FlightNativeCanvasHost *canvas_host = flight_create_native_canvas_host_with_text_host(text_host);
  CHECK(canvas_host != NULL);
  void *canvas = flight_get_native_canvas_host_capability(canvas_host);
  FlightWgpuImageHost *image_host = flight_create_wgpu_image_host();
  CHECK(image_host != NULL);
  void *images = flight_get_wgpu_image_host_capability(image_host);
  CHECK(canvas != NULL && images != NULL);

  CHECK(flight_create_gl_canvas_image_host(images, canvas) == NULL);
  FlightGlCanvasImageHost *canvas_images = flight_create_gl_canvas_image_host(canvas, images);
  CHECK(canvas_images != NULL && !flight_is_gl_canvas_image_host_destroyed(canvas_images));
  void *canvas_image_capability = flight_get_gl_canvas_image_host_capability(canvas_images);
  CHECK(canvas_image_capability != NULL);

  void *options = flight_gl_scene2d_render_preset();
  CHECK(options != NULL);
  CHECK(!flight_set_gl_render_state_options_canvas_image_host(options, canvas, images));
  CHECK(flight_set_gl_render_state_options_canvas_image_host(options, canvas,
                                                             canvas_image_capability));
  void *state = flight_create_gl_render_state(host, options);
  flight_free_gl_render_state_options(options);
  CHECK(state != NULL);
  flight_register_gl_standard_material(state);

  /* Gradients have no tessellated form, so they replay through the canvas shape rasterizer. */
  void *resolvers = flight_create_canvas_texture_resolvers(canvas);
  CHECK(resolvers != NULL);
  void *rasterizer = flight_create_gl_canvas_shape_rasterizer(resolvers);
  CHECK(rasterizer != NULL);
  flight_register_gl_shape_rasterizer(state, rasterizer);
  flight_register_standard_gl_canvas_shape_commands(state);
  flight_free_gl_render_state_shape_rasterizer(rasterizer);
  flight_free_canvas_texture_resolvers_arc(resolvers);

  static const char scene[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">"
      "<stop offset=\"0\" stop-color=\"#ff0000\"/><stop offset=\"1\" stop-color=\"#0000ff\"/>"
      "</linearGradient></defs>"
      "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
      "<rect x=\"0\" y=\"0\" width=\"24\" height=\"16\" fill=\"url(#g)\"/>"
      "</svg>";
  FlightNode *root = flight_create_scene2d_from_svg_document(scene, NULL, NULL);
  CHECK(root != NULL);
  FlightNode *label = flight_create_rich_text(NULL);
  CHECK(label != NULL);
  CHECK(flight_set_node2d_x(label, 26.0) && flight_set_node2d_y(label, 4.0));
  flight_set_rich_text_width(label, 22.0);
  flight_set_rich_text_height(label, 26.0);
  void *format = flight_create_text_format();
  CHECK(format != NULL);
  CHECK(flight_set_text_format_font(format, "square"));
  CHECK(flight_set_text_format_size(format, 20.0f));
  CHECK(flight_set_text_format_color(format, UINT32_C(0x00ff00ff)));
  flight_set_rich_text_default_text_format(label, format);
  flight_free_text_format_ref(format);
  flight_set_rich_text_string(label, "A");
  FlightNode *added = flight_add_node_child(root, label);
  CHECK(added != NULL);
  flight_free_node(added);

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  CHECK(target != NULL);
  CHECK(render_frame(host, state, target, root) == 0);

  /* The gradient runs red to blue across its rect; the rest of the frame is the white background. */
  const unsigned char *left = pixel_at(1, 8);
  const unsigned char *right = pixel_at(22, 8);
  CHECK(left[0] > 200 && left[2] < 60 && left[3] == 255);
  CHECK(right[2] > 200 && right[0] < 60 && right[3] == 255);
  const unsigned char *background = pixel_at(4, 28);
  CHECK(background[0] == 255 && background[1] == 255 && background[2] == 255);
  /* The glyph's square lands in the label's colour inside its field. */
  unsigned glyph_pixels = 0;
  for (int y = 4; y < 30; ++y) {
    for (int x = 26; x < WIDTH; ++x) {
      const unsigned char *pixel = pixel_at(x, y);
      if (pixel[0] < 16 && pixel[1] > 239 && pixel[2] < 16) {
        glyph_pixels += 1;
      }
    }
  }
  CHECK(glyph_pixels >= 16);

  /* A destroyed canvas image host retires its capability. */
  flight_destroy_gl_canvas_image_host(canvas_images);
  CHECK(flight_is_gl_canvas_image_host_destroyed(canvas_images));
  CHECK(flight_get_gl_canvas_image_host_capability(canvas_images) == NULL);

  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_free_node(label);
  flight_free_node(root);
  flight_destroy_wgpu_image_host(image_host);
  flight_destroy_native_canvas_host(canvas_host);
  flight_dispose_text_host(text_host);
  flight_destroy_sdl_host(host);
  printf("flight-ffi SDL GL canvas: ok\n");
  return 0;
}
