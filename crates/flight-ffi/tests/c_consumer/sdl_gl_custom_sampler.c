/* Strict C caller sampling a GL texture through samplers described per axis on the SDL GL host.
 *
 * A 2x1 texture, red then green, is drawn over the window with u running from -1 at the left edge
 * to 2 at the right, once per horizontal strip, each strip through a sampler whose u address mode
 * differs: repeat gives red, green, red, green, red, green across six bands; clamp-to-edge gives
 * red, red, red, green, green, green; mirror-repeat gives green, red, red, green, green, red. The
 * sampler setters are checked as well: a LOD bias other than zero is refused and explained as
 * unsupported, an invalid LOD range is refused, and an anisotropy above 1 needs linear filtering.
 *
 * Prints a skip line when SDL cannot open a GL window. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define WIDTH 32
#define HEIGHT 12
#define TOLERANCE 3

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
  FORMAT_RGBA8UNORM = 0,
  FORMAT_FLOAT32X2 = 1,
  STEP_VERTEX = 0,
  FILTER_NEAREST = 0,
  FILTER_LINEAR = 1,
  ADDRESS_CLAMP = 0,
  ADDRESS_REPEAT = 1,
  ADDRESS_MIRROR = 2,
  USAGE_VERTEX = 1,
  IMAGE_UNIT = 0,
};

static const char VERTEX_SOURCE[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "out vec2 v_uv;\n"
    "void main() { v_uv = vec2(a_position.x * 1.5 + 0.5, 0.5); gl_Position = vec4(a_position, 0.0, "
    "1.0); }\n";

static const char FRAGMENT_SOURCE[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_image;\n"
    "in vec2 v_uv;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = texture(u_image, v_uv); }\n";

static bool pixel_is(const unsigned char *frame, int x, int y_from_top, int r, int g, int b) {
  const unsigned char *pixel = frame + ((size_t)(HEIGHT - 1 - y_from_top) * WIDTH + x) * 4;
  if (abs(pixel[0] - r) <= TOLERANCE && abs(pixel[1] - g) <= TOLERANCE &&
      abs(pixel[2] - b) <= TOLERANCE) {
    return true;
  }
  fprintf(stderr, "pixel %d,%d is %u,%u,%u, expected %d,%d,%d\n", x, y_from_top, pixel[0],
          pixel[1], pixel[2], r, g, b);
  return false;
}

/* A nearest sampler addressing u with `address_u` and v with clamp-to-edge. */
static void *create_sampler(void *state, uint32_t address_u) {
  void *descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  if (descriptor == NULL) return NULL;
  void *sampler = NULL;
  if (flight_set_gl_custom_sampler_descriptor_address_modes(descriptor, address_u, ADDRESS_CLAMP,
                                                            ADDRESS_CLAMP)) {
    sampler = flight_create_gl_custom_sampler(state, descriptor);
  }
  flight_free_gl_custom_sampler_descriptor(descriptor);
  return sampler;
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl custom sampler", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl custom sampler: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  /* Samplers have no LOD bias; the setters refuse what a sampler cannot do. */
  void *descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_REPEAT);
  CHECK(descriptor != NULL);
  CHECK(flight_set_gl_custom_sampler_descriptor_lod_bias(descriptor, 0.0f));
  CHECK(!flight_set_gl_custom_sampler_descriptor_lod_bias(descriptor, 0.5f));
  char *explanation = flight_explain_gl_custom_sampler_lod_bias(0.5f);
  CHECK(explanation != NULL && strcmp(explanation, "unsupported") == 0);
  flight_free_string(explanation);
  CHECK(!flight_set_gl_custom_sampler_descriptor_lod_clamps(descriptor, -1.0f, 4.0f));
  CHECK(flight_set_gl_custom_sampler_descriptor_lod_clamps(descriptor, 0.0f, 4.0f));
  CHECK(!flight_set_gl_custom_sampler_descriptor_max_anisotropy(descriptor, 17));
  CHECK(flight_set_gl_custom_sampler_descriptor_max_anisotropy(descriptor, 4));
  /* Anisotropy needs every filter linear. */
  CHECK(flight_create_gl_custom_sampler(state, descriptor) == NULL);
  CHECK(flight_set_gl_custom_sampler_descriptor_filters(descriptor, FILTER_LINEAR, FILTER_LINEAR,
                                                        FILTER_LINEAR));
  void *anisotropic = flight_create_gl_custom_sampler(state, descriptor);
  CHECK(anisotropic != NULL);
  flight_free_gl_custom_sampler(anisotropic);
  flight_free_gl_custom_sampler_descriptor(descriptor);

  void *texture_descriptor =
      flight_create_gl_custom_texture_descriptor(DIMENSION_2D, FORMAT_RGBA8UNORM, 2, 1, 1, 1);
  void *texture = flight_create_gl_custom_texture(state, texture_descriptor);
  flight_free_gl_custom_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  const unsigned char texels[] = {255, 0, 0, 255, 0, 255, 0, 255};
  const uint32_t origin[3] = {0, 0, 0};
  const uint32_t extent[3] = {2, 1, 1};
  CHECK(flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                       (void *)texels, sizeof texels));
  void *view = flight_create_gl_custom_texture_view(texture, 0, 1);
  CHECK(view != NULL);
  void *samplers[3] = {create_sampler(state, ADDRESS_REPEAT), create_sampler(state, ADDRESS_CLAMP),
                       create_sampler(state, ADDRESS_MIRROR)};
  CHECK(samplers[0] != NULL && samplers[1] != NULL && samplers[2] != NULL);

  void *program = flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, FRAGMENT_SOURCE);
  CHECK(program != NULL);
  void *pipeline_descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  flight_free_gl_custom_shader_program(program);
  CHECK(pipeline_descriptor != NULL);
  CHECK(flight_append_gl_custom_render_pipeline_vertex_buffer(pipeline_descriptor, 8, STEP_VERTEX));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(pipeline_descriptor,
                                                                 FORMAT_FLOAT32X2, 0, 0));
  CHECK(flight_append_gl_custom_render_pipeline_texture_unit(pipeline_descriptor, "u_image",
                                                             IMAGE_UNIT));
  void *pipeline = flight_create_gl_custom_render_pipeline(state, pipeline_descriptor);
  flight_free_gl_custom_render_pipeline_descriptor(pipeline_descriptor);
  CHECK(pipeline != NULL);
  const float vertices[] = {-1.0f, -1.0f, 1.0f, -1.0f, 1.0f, 1.0f,
                            -1.0f, -1.0f, 1.0f, 1.0f,  -1.0f, 1.0f};
  void *vertex_buffer = flight_create_gl_custom_buffer(state, sizeof vertices, USAGE_VERTEX);
  CHECK(vertex_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, vertex_buffer, 0, (void *)vertices, sizeof vertices));

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *black = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(target != NULL && black != NULL);
  void *pass = flight_begin_gl_render_pass(state, target, black);
  flight_free_render_target_clear(black);
  CHECK(pass != NULL);
  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  for (uint32_t strip = 0; strip < 3; strip++) {
    CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view, samplers[strip]));
    CHECK(flight_set_gl_custom_draw_scissor_rect(draw, 0, strip * 4, WIDTH, 4));
    CHECK(flight_draw_gl_custom(draw, 6, 1, 0, 0));
  }
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);

  unsigned char frame[WIDTH * HEIGHT * 4];
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  /* Six bands of u, each a sixth of the window; 1 is red, 0 is green. */
  const int bands[6] = {2, 8, 13, 18, 24, 29};
  const int expected[3][6] = {{1, 0, 1, 0, 1, 0}, {1, 1, 1, 0, 0, 0}, {0, 1, 1, 0, 0, 1}};
  for (int strip = 0; strip < 3; strip++) {
    for (int band = 0; band < 6; band++) {
      const int red = expected[strip][band] ? 255 : 0;
      CHECK(pixel_is(frame, bands[band], strip * 4 + 2, red, 255 - red, 0));
    }
  }

  flight_free_gl_screen_render_target(target);
  flight_free_gl_custom_buffer(vertex_buffer);
  flight_free_gl_custom_render_pipeline(pipeline);
  for (int index = 0; index < 3; index++) flight_free_gl_custom_sampler(samplers[index]);
  flight_free_gl_custom_texture_view(view);
  flight_free_gl_custom_texture(texture);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl custom sampler: ok\n");
  return 0;
}
