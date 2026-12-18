/* Strict C caller drawing into render targets built from its own textures on the SDL GL host.
 *
 * Target A is single-sampled: an RGBA8 colour texture and a depth24plus-stencil8 texture. A Flight
 * pass begun on it clears green with depth 1; the caller then draws a red quad over its left half at
 * depth 0.5 and a blue quad over all of it at depth 0.75 with a less-than depth test, so the left
 * half stays red and the right half turns blue. Target B is multisampled 4x with a single-sampled
 * resolve texture: its pass clears yellow and the caller draws a magenta quad over the right half;
 * ending the pass resolves it. Target C holds stencil: its pass clears black with stencil 0, the
 * caller writes reference 1 over its left half with a replace operation, then draws blue over all
 * of it with an equal test, so only the left half turns blue. A Flight pass on the window then
 * samples A, B's resolve texture and C into three columns, and the frame is read back. In that
 * Flight pass a stencil pipeline and a stencil reference are refused: there the stencil is the
 * clip's.
 *
 * Refusals: a depth format is attachment-only for a sampled texture, a colour texture cannot be the
 * depth attachment, and a multisampled target needs its resolve texture.
 *
 * Prints a skip line when SDL cannot open a GL window. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define TARGET_SIZE 16
#define WIDTH 48
#define HEIGHT 16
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
  FORMAT_DEPTH24PLUS = 59,
  FORMAT_DEPTH24PLUS_STENCIL8 = 60,
  STEP_VERTEX = 0,
  FORMAT_FLOAT32X2 = 1,
  FORMAT_FLOAT32X3 = 2,
  COMPARE_ALWAYS = 0,
  COMPARE_LESS = 1,
  COMPARE_EQUAL = 5,
  STENCIL_KEEP = 0,
  STENCIL_REPLACE = 2,
  FACE_BOTH = 2,
  STENCIL_NONE = 0,
  STENCIL_WRITE = 1,
  STENCIL_TEST = 2,
  FILTER_NEAREST = 0,
  ADDRESS_CLAMP = 0,
  USAGE_VERTEX = 1,
  IMAGE_UNIT = 0,
};

static const char COLOR_VERTEX[] =
    "#version 300 es\n"
    "layout(location = 0) in vec3 a_position;\n"
    "layout(location = 1) in vec3 a_color;\n"
    "out vec3 v_color;\n"
    "void main() { v_color = a_color; gl_Position = vec4(a_position, 1.0); }\n";

static const char COLOR_FRAGMENT[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "in vec3 v_color;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = vec4(v_color, 1.0); }\n";

static const char SAMPLE_VERTEX[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "layout(location = 1) in vec2 a_uv;\n"
    "out vec2 v_uv;\n"
    "void main() { v_uv = a_uv; gl_Position = vec4(a_position, 0.0, 1.0); }\n";

static const char SAMPLE_FRAGMENT[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_image;\n"
    "in vec2 v_uv;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = texture(u_image, v_uv); }\n";

/* Two triangles covering x0..x1 at depth z, in one colour: position xyz, colour rgb. */
static void write_quad(float *out, float x0, float x1, float z, float r, float g, float b) {
  const float corners[6][2] = {{x0, -1.0f}, {x1, -1.0f}, {x1, 1.0f},
                               {x0, -1.0f}, {x1, 1.0f},  {x0, 1.0f}};
  for (int index = 0; index < 6; index++) {
    float *vertex = out + index * 6;
    vertex[0] = corners[index][0];
    vertex[1] = corners[index][1];
    vertex[2] = z;
    vertex[3] = r;
    vertex[4] = g;
    vertex[5] = b;
  }
}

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

static void *create_pipeline(void *state, const char *vertex, const char *fragment, uint64_t stride,
                             uint32_t position_format, uint32_t second_format,
                             uint64_t second_offset, bool sampled, bool depth_test, int stencil) {
  void *program = flight_create_gl_custom_shader_program(state, vertex, fragment);
  if (program == NULL) return NULL;
  void *descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  flight_free_gl_custom_shader_program(program);
  if (descriptor == NULL) return NULL;
  bool ok = flight_append_gl_custom_render_pipeline_vertex_buffer(descriptor, stride, STEP_VERTEX) &&
            flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, position_format, 0, 0) &&
            flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, second_format,
                                                                     second_offset, 1);
  if (ok && sampled) {
    ok = flight_append_gl_custom_render_pipeline_texture_unit(descriptor, "u_image", IMAGE_UNIT);
  }
  if (ok && depth_test) ok = flight_set_gl_custom_render_pipeline_depth(descriptor, true, COMPARE_LESS);
  if (ok && stencil == STENCIL_WRITE) {
    ok = flight_set_gl_custom_render_pipeline_stencil_face(descriptor, FACE_BOTH, COMPARE_ALWAYS,
                                                           STENCIL_KEEP, STENCIL_KEEP,
                                                           STENCIL_REPLACE) &&
         flight_set_gl_custom_render_pipeline_stencil_masks(descriptor, 0xff, 0xff);
  }
  if (ok && stencil == STENCIL_TEST) {
    ok = flight_set_gl_custom_render_pipeline_stencil_face(descriptor, FACE_BOTH, COMPARE_EQUAL,
                                                           STENCIL_KEEP, STENCIL_KEEP, STENCIL_KEEP);
  }
  void *pipeline = ok ? flight_create_gl_custom_render_pipeline(state, descriptor) : NULL;
  flight_free_gl_custom_render_pipeline_descriptor(descriptor);
  return pipeline;
}

/* Begins a pass on target cleared to the colour with depth 1, draws `count` vertices, ends it. */
static int draw_into(void *state, void *target, float r, float g, float b, void *pipeline,
                     void *vertex_buffer, uint32_t first, uint32_t count) {
  void *clear = flight_create_render_target_clear_color(r, g, b, 1.0f);
  CHECK(clear != NULL && flight_set_render_target_clear_depth(clear, 1.0f));
  void *pass = flight_begin_gl_render_pass(state, target, clear);
  flight_free_render_target_clear(clear);
  CHECK(pass != NULL);
  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(flight_draw_gl_custom(draw, count, 1, first, 0));
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  return 0;
}

/* Clears target C black with stencil 0, writes reference 1 over the left half, then draws blue over
 * all of it where the stencil equals 1. */
static int draw_stencil(void *state, void *target, void *write_pipeline, void *test_pipeline,
                        void *vertex_buffer) {
  void *clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(clear != NULL && flight_set_render_target_clear_stencil(clear, 0));
  void *pass = flight_begin_gl_render_pass(state, target, clear);
  flight_free_render_target_clear(clear);
  CHECK(pass != NULL);
  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(!flight_set_gl_custom_draw_stencil_reference(draw, 256));
  CHECK(flight_set_gl_custom_draw_stencil_reference(draw, 1));
  CHECK(flight_set_gl_custom_draw_pipeline(draw, write_pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 0, 0));
  CHECK(flight_set_gl_custom_draw_pipeline(draw, test_pipeline));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 6, 0));
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  return 0;
}

int main(void) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl custom render target", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl custom render target: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  /* A depth format is attachment-only for a sampled texture. */
  void *depth_descriptor = flight_create_gl_custom_texture_descriptor(
      DIMENSION_2D, FORMAT_DEPTH24PLUS, TARGET_SIZE, TARGET_SIZE, 1, 1);
  CHECK(flight_create_gl_custom_texture(state, depth_descriptor) == NULL);
  flight_free_gl_custom_texture_descriptor(depth_descriptor);

  void *color_a = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_RGBA8UNORM, 1);
  void *depth_a = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_DEPTH24PLUS_STENCIL8, 1);
  void *color_b = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_RGBA8UNORM, 4);
  void *depth_b = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_DEPTH24PLUS, 4);
  void *resolve_b = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                        FORMAT_RGBA8UNORM, 1);
  void *color_c = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_RGBA8UNORM, 1);
  void *depth_c = flight_create_gl_attachment_texture(state, TARGET_SIZE, TARGET_SIZE,
                                                      FORMAT_DEPTH24PLUS_STENCIL8, 1);
  CHECK(color_c != NULL && depth_c != NULL);
  CHECK(color_a != NULL && depth_a != NULL && color_b != NULL && depth_b != NULL &&
        resolve_b != NULL);
  CHECK(flight_get_gl_custom_texture_sample_count(color_b) == 4);
  /* A colour texture is not a depth attachment; a multisampled target needs its resolve texture. */
  CHECK(flight_create_gl_custom_render_target(state, color_a, color_a, NULL) == NULL);
  CHECK(flight_create_gl_custom_render_target(state, color_b, depth_b, NULL) == NULL);
  void *target_a = flight_create_gl_custom_render_target(state, color_a, depth_a, NULL);
  void *target_b = flight_create_gl_custom_render_target(state, color_b, depth_b, resolve_b);
  void *target_c = flight_create_gl_custom_render_target(state, color_c, depth_c, NULL);
  CHECK(target_a != NULL && target_b != NULL && target_c != NULL);

  void *color_pipeline = create_pipeline(state, COLOR_VERTEX, COLOR_FRAGMENT, 24, FORMAT_FLOAT32X3,
                                         FORMAT_FLOAT32X3, 12, false, true, STENCIL_NONE);
  void *sample_pipeline = create_pipeline(state, SAMPLE_VERTEX, SAMPLE_FRAGMENT, 16,
                                          FORMAT_FLOAT32X2, FORMAT_FLOAT32X2, 8, true, false,
                                          STENCIL_NONE);
  void *stencil_write_pipeline = create_pipeline(state, COLOR_VERTEX, COLOR_FRAGMENT, 24,
                                                 FORMAT_FLOAT32X3, FORMAT_FLOAT32X3, 12, false,
                                                 false, STENCIL_WRITE);
  void *stencil_test_pipeline = create_pipeline(state, COLOR_VERTEX, COLOR_FRAGMENT, 24,
                                                FORMAT_FLOAT32X3, FORMAT_FLOAT32X3, 12, false,
                                                false, STENCIL_TEST);
  CHECK(color_pipeline != NULL && sample_pipeline != NULL && stencil_write_pipeline != NULL &&
        stencil_test_pipeline != NULL);

  /* A: red left half at depth 0.5, then blue everywhere at depth 0.75. B: magenta right half. */
  float quads[18 * 6];
  write_quad(quads, -1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f);
  write_quad(quads + 36, -1.0f, 1.0f, 0.5f, 0.0f, 0.0f, 1.0f);
  write_quad(quads + 72, 0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 1.0f);
  void *quad_buffer = flight_create_gl_custom_buffer(state, sizeof quads, USAGE_VERTEX);
  CHECK(quad_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, quad_buffer, 0, (void *)quads, sizeof quads));
  CHECK(draw_into(state, target_a, 0.0f, 1.0f, 0.0f, color_pipeline, quad_buffer, 0, 12) == 0);
  CHECK(draw_into(state, target_b, 1.0f, 1.0f, 0.0f, color_pipeline, quad_buffer, 12, 6) == 0);
  /* C: the red left-half quad writes the stencil, then the full blue quad tests it. */
  CHECK(draw_stencil(state, target_c, stencil_write_pipeline, stencil_test_pipeline, quad_buffer) == 0);

  /* The window: A's colour texture, B's resolve texture and C's colour texture in three columns. */
  float samples[3 * 6 * 4];
  for (int column = 0; column < 3; column++) {
    const float x0 = -1.0f + (float)column * (2.0f / 3.0f);
    const float x1 = x0 + 2.0f / 3.0f;
    const float corners[6][4] = {{x0, -1.0f, 0.0f, 0.0f}, {x1, -1.0f, 1.0f, 0.0f},
                                 {x1, 1.0f, 1.0f, 1.0f},  {x0, -1.0f, 0.0f, 0.0f},
                                 {x1, 1.0f, 1.0f, 1.0f},  {x0, 1.0f, 0.0f, 1.0f}};
    for (int vertex = 0; vertex < 6; vertex++) {
      for (int component = 0; component < 4; component++) {
        samples[(column * 6 + vertex) * 4 + component] = corners[vertex][component];
      }
    }
  }
  void *sample_buffer = flight_create_gl_custom_buffer(state, sizeof samples, USAGE_VERTEX);
  CHECK(sample_buffer != NULL);
  CHECK(flight_write_gl_custom_buffer(state, sample_buffer, 0, (void *)samples, sizeof samples));
  void *view_a = flight_create_gl_custom_texture_view(color_a, 0, 1);
  void *view_b = flight_create_gl_custom_texture_view(resolve_b, 0, 1);
  void *view_c = flight_create_gl_custom_texture_view(color_c, 0, 1);
  CHECK(view_a != NULL && view_b != NULL && view_c != NULL);
  CHECK(flight_create_gl_custom_texture_view(color_b, 0, 1) == NULL);
  void *sampler_descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  void *sampler = flight_create_gl_custom_sampler(state, sampler_descriptor);
  flight_free_gl_custom_sampler_descriptor(sampler_descriptor);
  CHECK(sampler != NULL);

  void *screen = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *black = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(screen != NULL && black != NULL);
  void *pass = flight_begin_gl_render_pass(state, screen, black);
  flight_free_render_target_clear(black);
  CHECK(pass != NULL);
  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  CHECK(flight_set_gl_custom_draw_pipeline(draw, sample_pipeline));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, sample_buffer, 0));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view_a, sampler));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 0, 0));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view_b, sampler));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 6, 0));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view_c, sampler));
  CHECK(flight_draw_gl_custom(draw, 6, 1, 12, 0));
  /* In Flight's pass the stencil is the clip's: no stencil pipeline, no reference. */
  CHECK(!flight_set_gl_custom_draw_pipeline(draw, stencil_test_pipeline));
  CHECK(!flight_set_gl_custom_draw_stencil_reference(draw, 1));
  CHECK(flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);

  unsigned char frame[WIDTH * HEIGHT * 4];
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  for (int y = 1; y < HEIGHT; y += 6) {
    CHECK(pixel_is(frame, 3, y, 255, 0, 0));
    CHECK(pixel_is(frame, 12, y, 0, 0, 255));
    CHECK(pixel_is(frame, 19, y, 255, 255, 0));
    CHECK(pixel_is(frame, 28, y, 255, 0, 255));
    CHECK(pixel_is(frame, 35, y, 0, 0, 255));
    CHECK(pixel_is(frame, 44, y, 0, 0, 0));
  }

  /* The targets own only their framebuffers; the caller's textures outlive them. */
  flight_free_gl_texture_render_target(target_c);
  flight_free_gl_texture_render_target(target_a);
  flight_free_gl_texture_render_target(target_b);
  flight_free_gl_custom_sampler(sampler);
  flight_free_gl_custom_texture_view(view_c);
  flight_free_gl_custom_texture_view(view_b);
  flight_free_gl_custom_texture_view(view_a);
  flight_free_gl_custom_buffer(sample_buffer);
  flight_free_gl_custom_buffer(quad_buffer);
  flight_free_gl_custom_render_pipeline(stencil_test_pipeline);
  flight_free_gl_custom_render_pipeline(stencil_write_pipeline);
  flight_free_gl_custom_render_pipeline(sample_pipeline);
  flight_free_gl_custom_render_pipeline(color_pipeline);
  flight_free_gl_custom_texture(depth_c);
  flight_free_gl_custom_texture(color_c);
  flight_free_gl_custom_texture(resolve_b);
  flight_free_gl_custom_texture(depth_b);
  flight_free_gl_custom_texture(color_b);
  flight_free_gl_custom_texture(depth_a);
  flight_free_gl_custom_texture(color_a);
  flight_free_gl_screen_render_target(screen);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl custom render target: ok\n");
  return 0;
}
