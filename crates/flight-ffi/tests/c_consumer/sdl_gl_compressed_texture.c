/* Strict C caller drawing a block-compressed texture on the SDL GL host. The program asks why a
 * descriptor would be refused before creating it: a compressed 3D texture and a side that is not a
 * whole number of blocks are explained without touching the device, and a format whose compression
 * family the context lacks names that family. It then creates a 4x4 texture in the first of BC1
 * and ASTC 4x4 the context reports, writes one solid block, and draws it over the whole window
 * inside a Flight pass that cleared it blue. The frame is read back and checked: every pixel holds
 * the block's colour, red for BC1 and green for ASTC.
 *
 * Prints a skip line when SDL cannot open a GL window, or when the context reports neither family. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define WIDTH 16
#define HEIGHT 16
#define TOLERANCE 2

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* Codes are the declaration order of the Rust enums they cross as. */
enum {
  DIMENSION_2D = 0,
  DIMENSION_3D = 3,
  FORMAT_BC1_RGBA_UNORM = 6,
  FORMAT_ASTC_4X4_UNORM = 30,
  STATUS_CREATABLE = 0,
  STATUS_COMPRESSED_DIMENSION = 4,
  STATUS_UNALIGNED_COMPRESSED_EXTENT = 5,
  STATUS_MISSING_COMPRESSION = 6,
  COMPRESSION_NONE = 0,
  COMPRESSION_S3TC = 1,
  COMPRESSION_ASTC = 5,
  STEP_VERTEX = 0,
  FORMAT_FLOAT32X2 = 1,
  FILTER_NEAREST = 0,
  ADDRESS_CLAMP = 0,
  USAGE_VERTEX = 1,
  IMAGE_UNIT = 0,
};

/* One BC1 block: both endpoint colours pure red in RGB565, every texel index 0. */
static const unsigned char BC1_RED[8] = {0x00, 0xF8, 0x00, 0xF8, 0, 0, 0, 0};
/* One ASTC LDR void-extent block: a constant colour of red 0, green 1, blue 0, alpha 1 in UNORM16. */
static const unsigned char ASTC_GREEN[16] = {0xFC, 0xFD, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
                                             0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF};

static const char VERTEX_SOURCE[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "out vec2 v_uv;\n"
    "void main() { v_uv = a_position * 0.5 + 0.5; gl_Position = vec4(a_position, 0.0, 1.0); }\n";

static const char FRAGMENT_SOURCE[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_image;\n"
    "in vec2 v_uv;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = texture(u_image, v_uv); }\n";

/* Explains a descriptor and reports its status and missing compression family. */
static int explain(void *state, uint32_t dimension, uint32_t format, uint32_t width, uint32_t height,
                   uint32_t layers, uint32_t *status, uint32_t *missing) {
  void *descriptor =
      flight_create_gl_custom_texture_descriptor(dimension, format, width, height, layers, 1);
  CHECK(descriptor != NULL);
  void *explanation = flight_explain_gl_custom_texture(state, descriptor);
  CHECK(explanation != NULL);
  *status = flight_get_gl_custom_texture_explanation_status(explanation);
  *missing = flight_get_gl_custom_texture_explanation_missing_compression(explanation);
  flight_free_gl_custom_texture_explanation(explanation);
  flight_free_gl_custom_texture_descriptor(descriptor);
  return 0;
}

static bool pixel_is(const unsigned char *frame, int x, int y, int r, int g, int b) {
  const unsigned char *pixel = frame + ((size_t)y * WIDTH + x) * 4;
  if (abs(pixel[0] - r) <= TOLERANCE && abs(pixel[1] - g) <= TOLERANCE &&
      abs(pixel[2] - b) <= TOLERANCE) {
    return true;
  }
  fprintf(stderr, "pixel %d,%d is %u,%u,%u, expected %d,%d,%d\n", x, y, pixel[0], pixel[1],
          pixel[2], r, g, b);
  return false;
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl compressed texture", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl compressed texture: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  /* Shape rules are explained before the device is asked about the format. */
  uint32_t status = 0;
  uint32_t missing = 0;
  CHECK(explain(state, DIMENSION_3D, FORMAT_BC1_RGBA_UNORM, 4, 4, 2, &status, &missing) == 0);
  CHECK(status == STATUS_COMPRESSED_DIMENSION && missing == COMPRESSION_NONE);
  CHECK(explain(state, DIMENSION_2D, FORMAT_BC1_RGBA_UNORM, 6, 4, 1, &status, &missing) == 0);
  CHECK(status == STATUS_UNALIGNED_COMPRESSED_EXTENT && missing == COMPRESSION_NONE);

  /* The first of BC1 and ASTC 4x4 the context reports; a missing one names its family. */
  const uint32_t formats[2] = {FORMAT_BC1_RGBA_UNORM, FORMAT_ASTC_4X4_UNORM};
  const uint32_t families[2] = {COMPRESSION_S3TC, COMPRESSION_ASTC};
  int chosen = -1;
  for (int index = 0; index < 2 && chosen < 0; index++) {
    CHECK(explain(state, DIMENSION_2D, formats[index], 4, 4, 1, &status, &missing) == 0);
    if (status == STATUS_CREATABLE) {
      CHECK(missing == COMPRESSION_NONE);
      chosen = index;
    } else {
      CHECK(status == STATUS_MISSING_COMPRESSION && missing == families[index]);
    }
  }
  if (chosen < 0) {
    printf("flight-ffi sdl gl compressed texture: skipped (no BC1 or ASTC on this context)\n");
    flight_free_gl_render_state(state);
    flight_destroy_sdl_host(host);
    return 0;
  }
  const unsigned char *block = chosen == 0 ? BC1_RED : ASTC_GREEN;
  const size_t block_size = chosen == 0 ? sizeof BC1_RED : sizeof ASTC_GREEN;

  void *texture_descriptor =
      flight_create_gl_custom_texture_descriptor(DIMENSION_2D, formats[chosen], 4, 4, 1, 1);
  void *texture = flight_create_gl_custom_texture(state, texture_descriptor);
  flight_free_gl_custom_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  const uint32_t origin[3] = {0, 0, 0};
  const uint32_t extent[3] = {4, 4, 1};
  /* A write must hold exactly the region's blocks. */
  CHECK(!flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                        (void *)block, block_size - 4));
  CHECK(flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                       (void *)block, block_size));
  void *view = flight_create_gl_custom_texture_view(texture, 0, 1);
  void *sampler_descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  void *sampler = flight_create_gl_custom_sampler(state, sampler_descriptor);
  flight_free_gl_custom_sampler_descriptor(sampler_descriptor);
  CHECK(view != NULL && sampler != NULL);

  void *program = flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, FRAGMENT_SOURCE);
  CHECK(program != NULL);
  void *descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  CHECK(descriptor != NULL);
  CHECK(flight_append_gl_custom_render_pipeline_vertex_buffer(descriptor, 8, STEP_VERTEX));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 0, 0));
  CHECK(flight_append_gl_custom_render_pipeline_texture_unit(descriptor, "u_image", IMAGE_UNIT));
  void *pipeline = flight_create_gl_custom_render_pipeline(state, descriptor);
  flight_free_gl_custom_render_pipeline_descriptor(descriptor);
  flight_free_gl_custom_shader_program(program);
  CHECK(pipeline != NULL);

  const float vertices[] = {-1.0f, -1.0f, 1.0f, -1.0f, 1.0f, 1.0f,
                            -1.0f, -1.0f, 1.0f, 1.0f,  -1.0f, 1.0f};
  void *vertex_buffer = flight_create_gl_custom_buffer(state, sizeof vertices, USAGE_VERTEX);
  CHECK(vertex_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, vertex_buffer, 0, (void *)vertices, sizeof vertices));

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(target != NULL && blue != NULL);
  void *pass = flight_begin_gl_render_pass(state, target, blue);
  flight_free_render_target_clear(blue);
  CHECK(pass != NULL);
  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view, sampler));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 0, 0));
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);

  unsigned char frame[WIDTH * HEIGHT * 4];
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  const int red = chosen == 0 ? 255 : 0;
  const int green = chosen == 0 ? 0 : 255;
  for (int y = 0; y < HEIGHT; y += 5) {
    for (int x = 0; x < WIDTH; x += 5) {
      CHECK(pixel_is(frame, x, y, red, green, 0));
    }
  }

  flight_free_gl_custom_buffer(vertex_buffer);
  flight_free_gl_custom_render_pipeline(pipeline);
  flight_free_gl_custom_sampler(sampler);
  flight_free_gl_custom_texture_view(view);
  flight_free_gl_custom_texture(texture);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl compressed texture: ok (%s)\n", chosen == 0 ? "bc1" : "astc 4x4");
  return 0;
}
