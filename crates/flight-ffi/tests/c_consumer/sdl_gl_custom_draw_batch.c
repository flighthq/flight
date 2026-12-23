/* Strict C caller drawing many custom draws in one call on the SDL GL host.
 *
 * Four quads sit side by side, six vertices each, with an index buffer that lists the vertices in
 * order. A uniform buffer holds four tints 256 bytes apart. One indexed batch draws the four quads,
 * each through the same uniform binding moved by its own dynamic offset, so the window reads red,
 * green, blue, white from left to right. A second frame draws the same quads as one non-indexed
 * batch with the offsets reversed, and reads white, blue, green, red. A misaligned offset, an offset
 * count that does not match, a range past the index buffer and a NULL range array with a non-zero
 * count are each refused, and a refused batch draws nothing.
 *
 * Prints a skip line when SDL cannot open a GL window. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define WIDTH 32
#define HEIGHT 8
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
  STEP_VERTEX = 0,
  FORMAT_FLOAT32X2 = 1,
  INDEX_UINT16 = 0,
  USAGE_VERTEX = 1,
  USAGE_INDEX = 2,
  USAGE_UNIFORM = 4,
  TINT_BINDING = 0,
};

static const char VERTEX_SOURCE[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "void main() { gl_Position = vec4(a_position, 0.0, 1.0); }\n";

static const char FRAGMENT_SOURCE[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "layout(std140) uniform Tint { vec4 u_tint; };\n"
    "out vec4 o_color;\n"
    "void main() { o_color = u_tint; }\n";

static const float TINTS[4][4] = {
    {1.0f, 0.0f, 0.0f, 1.0f}, {0.0f, 1.0f, 0.0f, 1.0f}, {0.0f, 0.0f, 1.0f, 1.0f}, {1.0f, 1.0f, 1.0f, 1.0f}};

static bool pixel_is(const unsigned char *frame, int x, int r, int g, int b) {
  const unsigned char *pixel = frame + ((size_t)(HEIGHT / 2) * WIDTH + x) * 4;
  if (abs(pixel[0] - r) <= TOLERANCE && abs(pixel[1] - g) <= TOLERANCE &&
      abs(pixel[2] - b) <= TOLERANCE) {
    return true;
  }
  fprintf(stderr, "pixel %d is %u,%u,%u, expected %d,%d,%d\n", x, pixel[0], pixel[1], pixel[2], r, g,
          b);
  return false;
}

/* Each quad's colour, left to right, is the tint at the given index. */
static int check_quads(const unsigned char *frame, const int order[4]) {
  for (int quad = 0; quad < 4; quad++) {
    const float *tint = TINTS[order[quad]];
    CHECK(pixel_is(frame, quad * 8 + 4, (int)(tint[0] * 255.0f), (int)(tint[1] * 255.0f),
                   (int)(tint[2] * 255.0f)));
  }
  return 0;
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl custom draw batch", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl custom draw batch: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  void *program = flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, FRAGMENT_SOURCE);
  CHECK(program != NULL);
  void *descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  flight_free_gl_custom_shader_program(program);
  CHECK(descriptor != NULL);
  CHECK(flight_append_gl_custom_render_pipeline_vertex_buffer(descriptor, 8, STEP_VERTEX));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 0, 0));
  CHECK(flight_append_gl_custom_render_pipeline_uniform_block(descriptor, "Tint", TINT_BINDING));
  void *pipeline = flight_create_gl_custom_render_pipeline(state, descriptor);
  flight_free_gl_custom_render_pipeline_descriptor(descriptor);
  CHECK(pipeline != NULL);

  /* Four quads, each a quarter of the window wide, as two triangles of six vertices. */
  float vertices[4 * 6 * 2];
  uint16_t indices[4 * 6];
  for (int quad = 0; quad < 4; quad++) {
    const float x0 = -1.0f + (float)quad * 0.5f;
    const float x1 = x0 + 0.5f;
    const float corners[6][2] = {{x0, -1.0f}, {x1, -1.0f}, {x1, 1.0f},
                                 {x0, -1.0f}, {x1, 1.0f},  {x0, 1.0f}};
    for (int vertex = 0; vertex < 6; vertex++) {
      vertices[(quad * 6 + vertex) * 2] = corners[vertex][0];
      vertices[(quad * 6 + vertex) * 2 + 1] = corners[vertex][1];
      indices[quad * 6 + vertex] = (uint16_t)(quad * 6 + vertex);
    }
  }
  unsigned char tints[1024] = {0};
  for (int tint = 0; tint < 4; tint++) {
    float *slot = (float *)(tints + tint * 256);
    for (int channel = 0; channel < 4; channel++) slot[channel] = TINTS[tint][channel];
  }
  void *vertex_buffer = flight_create_gl_custom_buffer(state, sizeof vertices, USAGE_VERTEX);
  void *index_buffer = flight_create_gl_custom_buffer(state, sizeof indices, USAGE_INDEX);
  void *uniform_buffer = flight_create_gl_custom_buffer(state, sizeof tints, USAGE_UNIFORM);
  CHECK(vertex_buffer != NULL && index_buffer != NULL && uniform_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, vertex_buffer, 0, (void *)vertices, sizeof vertices));
  CHECK(flight_write_gl_custom_buffer(state, index_buffer, 0, (void *)indices, sizeof indices));
  CHECK(flight_write_gl_custom_buffer(state, uniform_buffer, 0, (void *)tints, sizeof tints));

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  CHECK(target != NULL);
  unsigned char frame[WIDTH * HEIGHT * 4];
  for (int pass_index = 0; pass_index < 2; pass_index++) {
    void *black = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
    CHECK(black != NULL);
    void *pass = flight_begin_gl_render_pass(state, target, black);
    flight_free_render_target_clear(black);
    CHECK(pass != NULL);
    void *draw = flight_begin_gl_custom_draw(state);
    CHECK(draw != NULL);
    CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
    CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
    CHECK(flight_set_gl_custom_draw_index_buffer(draw, index_buffer, INDEX_UINT16, 0));
    CHECK(flight_set_gl_custom_draw_uniform_buffer(draw, TINT_BINDING, uniform_buffer, 0, 16));
    if (pass_index == 0) {
      /* index_count, instance_count, first_index, base_vertex, first_instance per draw. */
      const uint32_t ranges[4 * 5] = {6, 1, 0, 0, 0, 6, 1, 6, 0, 0, 6, 1, 12, 0, 0, 6, 1, 18, 0, 0};
      const uint32_t offsets[4] = {0, 256, 512, 768};
      const uint32_t misaligned[4] = {0, 256, 1, 768};
      const uint32_t past_end[5] = {6, 1, 20, 0, 0};
      CHECK(!flight_draw_gl_custom_indexed_batch(draw, (void *)ranges, 4, (void *)misaligned, 4));
      CHECK(!flight_draw_gl_custom_indexed_batch(draw, (void *)ranges, 4, (void *)offsets, 3));
      CHECK(!flight_draw_gl_custom_indexed_batch(draw, (void *)past_end, 1, NULL, 0));
      CHECK(!flight_draw_gl_custom_indexed_batch(draw, NULL, 2, NULL, 0));
      CHECK(flight_draw_gl_custom_indexed_batch(draw, NULL, 0, NULL, 0));
      CHECK(flight_draw_gl_custom_indexed_batch(draw, (void *)ranges, 4, (void *)offsets, 4));
    } else {
      /* vertex_count, instance_count, first_vertex, first_instance per draw. */
      const uint32_t ranges[4 * 4] = {6, 1, 0, 0, 6, 1, 6, 0, 6, 1, 12, 0, 6, 1, 18, 0};
      const uint32_t reversed[4] = {768, 512, 256, 0};
      const uint32_t past_end[4] = {6, 1, 19, 0};
      CHECK(!flight_draw_gl_custom_batch(draw, (void *)past_end, 1, NULL, 0));
      CHECK(flight_draw_gl_custom_batch(draw, (void *)ranges, 4, (void *)reversed, 4));
    }
    CHECK(flight_end_gl_custom_draw(draw));
    flight_free_gl_custom_draw(draw);
    CHECK(flight_end_gl_render_pass(state, pass));
    flight_free_gl_render_pass(pass);
    CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
    const int forward[4] = {0, 1, 2, 3};
    const int backward[4] = {3, 2, 1, 0};
    CHECK(check_quads(frame, pass_index == 0 ? forward : backward) == 0);
  }

  flight_free_gl_screen_render_target(target);
  flight_free_gl_custom_buffer(uniform_buffer);
  flight_free_gl_custom_buffer(index_buffer);
  flight_free_gl_custom_buffer(vertex_buffer);
  flight_free_gl_custom_render_pipeline(pipeline);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl custom draw batch: ok\n");
  return 0;
}
