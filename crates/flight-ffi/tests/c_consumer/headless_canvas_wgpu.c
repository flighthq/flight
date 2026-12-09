/* A rich text node and a gradient-filled shape on the headless WGPU host. Both draw into native
 * canvas surfaces: the rich text through the canvas host's text-host glyphs, the gradient through
 * the canvas shape rasterizer. The WGPU canvas image host lends those surfaces to the renderer as
 * live external images, and the frame reads back the glyph in its colour and the gradient's ends. */

#include "flight_ffi.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(condition)                                                                         \
  do {                                                                                           \
    if (!(condition)) {                                                                          \
      fprintf(stderr, "flight-ffi headless canvas wgpu: failed line %d: %s\n", __LINE__,         \
              #condition);                                                                       \
      return 1;                                                                                  \
    }                                                                                            \
  } while (0)

#define WIDTH 48
#define HEIGHT 32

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

static uint8_t red_of(uint32_t pixel) { return (uint8_t)(pixel >> 24); }
static uint8_t blue_of(uint32_t pixel) { return (uint8_t)(pixel >> 8); }

/* Prepares, draws and submits one frame of root into target. */
static int render_frame(void *state, void *proxies, void *target, FlightNode *root) {
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);
  return 0;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  size_t font_length = 0;
  uint8_t *font = read_file(argv[1], &font_length);
  CHECK(font != NULL);

  FlightHeadlessHost *headless = flight_create_headless_host(NULL);
  if (headless == NULL) {
    free(font);
    printf("flight-ffi headless canvas wgpu: skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(headless);
  void *target = flight_create_headless_host_render_target(headless, WIDTH, HEIGHT);
  CHECK(device != NULL && target != NULL);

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

  /* The canvas image host takes a canvas capability and a WGPU image capability, in that order. */
  CHECK(flight_create_wgpu_canvas_image_host(NULL, images) == NULL);
  CHECK(flight_create_wgpu_canvas_image_host(canvas, NULL) == NULL);
  CHECK(flight_create_wgpu_canvas_image_host(images, canvas) == NULL);
  FlightWgpuCanvasImageHost *canvas_images = flight_create_wgpu_canvas_image_host(canvas, images);
  CHECK(canvas_images != NULL && !flight_is_wgpu_canvas_image_host_destroyed(canvas_images));
  void *canvas_image_capability = flight_get_wgpu_canvas_image_host_capability(canvas_images);
  CHECK(canvas_image_capability != NULL);

  void *options = flight_create_wgpu_render_state_options();
  CHECK(options != NULL);
  CHECK(flight_set_wgpu_render_state_options_format(options, 0));
  CHECK(!flight_set_wgpu_render_state_options_canvas_image_host(NULL, canvas,
                                                                canvas_image_capability));
  CHECK(!flight_set_wgpu_render_state_options_canvas_image_host(options, canvas, images));
  CHECK(flight_set_wgpu_render_state_options_canvas_image_host(options, canvas,
                                                               canvas_image_capability));
  void *state = flight_create_wgpu_render_state(device, options);
  flight_free_wgpu_render_state_options(options);
  CHECK(state != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);

  /* Gradients have no tessellated form, so they replay through the canvas shape rasterizer. */
  void *resolvers = flight_create_canvas_texture_resolvers(canvas);
  CHECK(resolvers != NULL);
  void *rasterizer = flight_create_wgpu_canvas_shape_rasterizer(resolvers);
  CHECK(rasterizer != NULL);
  flight_register_wgpu_shape_rasterizer(state, rasterizer);
  flight_register_standard_wgpu_canvas_shape_commands(state);
  flight_free_wgpu_render_state_shape_rasterizer(rasterizer);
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

  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(proxies != NULL);
  CHECK(render_frame(state, proxies, target, root) == 0);

  void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(bitmap != NULL);
  /* The gradient runs red to blue across its rect; the rest of the frame is the white background. */
  uint32_t left = flight_get_bitmap_pixel(bitmap, 1, 8);
  uint32_t right = flight_get_bitmap_pixel(bitmap, 22, 8);
  CHECK(red_of(left) > 200 && blue_of(left) < 60 && (left & 0xff) == 0xff);
  CHECK(blue_of(right) > 200 && red_of(right) < 60 && (right & 0xff) == 0xff);
  CHECK(flight_get_bitmap_pixel(bitmap, 4, 28) == UINT32_C(0xffffffff));
  /* The glyph's square lands in the label's colour inside its field. */
  unsigned glyph_pixels = 0;
  for (uint32_t y = 4; y < 30; ++y) {
    for (uint32_t x = 26; x < 48; ++x) {
      if (flight_get_bitmap_pixel(bitmap, x, y) == UINT32_C(0x00ff00ff)) {
        glyph_pixels += 1;
      }
    }
  }
  CHECK(glyph_pixels >= 16);
  flight_free_bitmap_ref(bitmap);

  /* A destroyed canvas image host retires its capability; the state keeps what it cloned. */
  flight_destroy_wgpu_canvas_image_host(canvas_images);
  flight_destroy_wgpu_canvas_image_host(canvas_images);
  CHECK(flight_is_wgpu_canvas_image_host_destroyed(canvas_images));
  CHECK(flight_get_wgpu_canvas_image_host_capability(canvas_images) == NULL);
  void *late_options = flight_create_wgpu_render_state_options();
  CHECK(late_options != NULL);
  CHECK(!flight_set_wgpu_render_state_options_canvas_image_host(late_options, canvas,
                                                                canvas_image_capability));
  flight_free_wgpu_render_state_options(late_options);

  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(label);
  flight_free_node(root);
  flight_destroy_headless_host(headless);
  flight_destroy_wgpu_image_host(image_host);
  flight_destroy_native_canvas_host(canvas_host);
  flight_dispose_text_host(text_host);
  printf("flight-ffi headless canvas wgpu: ok\n");
  return 0;
}
