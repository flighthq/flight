/* Strict C caller drawing on the SDL GL host: the program builds its own GL objects through
 * Flight — a GLSL program, a pipeline with a vertex layout, a uniform block and a sampler unit,
 * vertex, index and uniform buffers, a texture with a view and a sampler — opens an explicit custom
 * draw inside a Flight pass that cleared the window blue, records an indexed quad scissored to the
 * top half of the window, and ends the draw so Flight replays it. The frame is read back and checked
 * pixel by pixel: the top half holds the two texels tinted by the uniform, the bottom half keeps
 * Flight's blue. A second pipeline then blends the bottom-left quarter by the caller's blend
 * constant alone, scaling the blue there by the constant's blue channel.
 *
 * Prints a skip line when SDL cannot open a GL window. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define WIDTH 32
#define HEIGHT 16
#define TOLERANCE 6

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* The shared C codes: vertex step 0 vertex, vertex format 1 Float32x2, index format 0 Uint16,
 * texture dimension 0 2D, texture format 0 Rgba8Unorm, filter 0 nearest, address 0 clamp. */
enum {
  STEP_VERTEX = 0,
  FORMAT_FLOAT32X2 = 1,
  INDEX_UINT16 = 0,
  DIMENSION_2D = 0,
  FORMAT_RGBA8UNORM = 0,
  FILTER_NEAREST = 0,
  ADDRESS_CLAMP = 0,
  USAGE_VERTEX = 1,
  USAGE_INDEX = 2,
  USAGE_UNIFORM = 4,
  TINT_BINDING = 2,
  IMAGE_UNIT = 3,
  BLEND_ZERO = 0,
  BLEND_CONSTANT = 11,
  BLEND_ADD = 0,
};

static const char VERTEX_SOURCE[] =
    "#version 300 es\n"
    "layout(location = 0) in vec2 a_position;\n"
    "layout(location = 1) in vec2 a_uv;\n"
    "out vec2 v_uv;\n"
    "void main() { v_uv = a_uv; gl_Position = vec4(a_position, 0.0, 1.0); }\n";

static const char FRAGMENT_SOURCE[] =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_image;\n"
    "layout(std140) uniform Tint { vec4 u_tint; };\n"
    "in vec2 v_uv;\n"
    "out vec4 o_color;\n"
    "void main() { o_color = texture(u_image, v_uv) * u_tint; }\n";

static bool near(unsigned char actual, int expected) {
  return abs((int)actual - expected) <= TOLERANCE;
}

/* Readback is bottom-up as GL stores it: row 0 is the bottom of the window. */
static bool pixel_is(const unsigned char *frame, int x, int y_from_top, int r, int g, int b) {
  const unsigned char *pixel = frame + ((size_t)(HEIGHT - 1 - y_from_top) * WIDTH + x) * 4;
  if (near(pixel[0], r) && near(pixel[1], g) && near(pixel[2], b)) {
    return true;
  }
  fprintf(stderr, "pixel %d,%d is %u,%u,%u, expected %d,%d,%d\n", x, y_from_top, pixel[0],
          pixel[1], pixel[2], r, g, b);
  return false;
}

int main(void) {
  void *options = flight_create_sdl_host_options("flight-ffi sdl gl custom draw", WIDTH, HEIGHT,
                                                 true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl custom draw: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_render_infrastructure();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  /* A program that fails to build explains why and creates nothing. */
  char *reason = flight_explain_gl_custom_shader_program(state, VERTEX_SOURCE, "not glsl");
  CHECK(reason != NULL && strlen(reason) > 0);
  flight_free_string(reason);
  CHECK(flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, "not glsl") == NULL);
  void *program = flight_create_gl_custom_shader_program(state, VERTEX_SOURCE, FRAGMENT_SOURCE);
  CHECK(program != NULL);

  void *descriptor = flight_create_gl_custom_render_pipeline_descriptor(program);
  CHECK(descriptor != NULL);
  CHECK(!flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 0,
                                                                  0));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_buffer(descriptor, 16, STEP_VERTEX));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 0,
                                                                 0));
  CHECK(flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 8,
                                                                 1));
  CHECK(!flight_append_gl_custom_render_pipeline_vertex_attribute(descriptor, FORMAT_FLOAT32X2, 12,
                                                                  2));
  CHECK(flight_append_gl_custom_render_pipeline_uniform_block(descriptor, "Tint", TINT_BINDING));
  CHECK(flight_append_gl_custom_render_pipeline_texture_unit(descriptor, "u_image", IMAGE_UNIT));
  void *pipeline = flight_create_gl_custom_render_pipeline(state, descriptor);
  CHECK(pipeline != NULL);
  /* The same descriptor blended as destination * constant, ignoring what the shader writes. */
  CHECK(flight_set_gl_custom_render_pipeline_blend(descriptor, BLEND_ZERO, BLEND_CONSTANT, BLEND_ADD,
                                                   BLEND_ZERO, BLEND_CONSTANT, BLEND_ADD));
  void *constant_pipeline = flight_create_gl_custom_render_pipeline(state, descriptor);
  CHECK(constant_pipeline != NULL);
  /* The pipeline holds the program: releasing both handles keeps the pipeline drawable. */
  flight_free_gl_custom_render_pipeline_descriptor(descriptor);
  flight_free_gl_custom_shader_program(program);

  /* A quad over the whole window, u running left to right across the two texels. */
  const float vertices[] = {-1.0f, -1.0f, 0.0f, 0.5f, 1.0f, -1.0f, 1.0f, 0.5f,
                            1.0f,  1.0f,  1.0f, 0.5f, -1.0f, 1.0f, 0.0f, 0.5f};
  const uint16_t indices[] = {0, 1, 2, 0, 2, 3};
  const float tint[] = {0.5f, 1.0f, 1.0f, 1.0f};
  const unsigned char texels[] = {255, 0, 0, 255, 0, 255, 0, 255};
  void *vertex_buffer = flight_create_gl_custom_buffer(state, sizeof vertices, USAGE_VERTEX);
  void *index_buffer = flight_create_gl_custom_buffer(state, 12, USAGE_INDEX);
  void *uniform_buffer = flight_create_gl_custom_buffer(state, 256, USAGE_UNIFORM);
  CHECK(vertex_buffer != NULL && index_buffer != NULL && uniform_buffer != NULL);
  CHECK(flight_create_gl_custom_buffer(state, 6, USAGE_VERTEX) == NULL);
  CHECK(flight_write_gl_custom_buffer(state, vertex_buffer, 0, (void *)vertices, sizeof vertices));
  CHECK(flight_write_gl_custom_buffer(state, index_buffer, 0, (void *)indices, sizeof indices));
  CHECK(flight_write_gl_custom_buffer(state, uniform_buffer, 0, (void *)tint, sizeof tint));
  CHECK(!flight_write_gl_custom_buffer(state, uniform_buffer, 2, (void *)tint, sizeof tint));

  void *texture_descriptor =
      flight_create_gl_custom_texture_descriptor(DIMENSION_2D, FORMAT_RGBA8UNORM, 2, 1, 1, 1);
  CHECK(texture_descriptor != NULL);
  void *texture = flight_create_gl_custom_texture(state, texture_descriptor);
  flight_free_gl_custom_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  const uint32_t origin[3] = {0, 0, 0};
  const uint32_t extent[3] = {2, 1, 1};
  CHECK(flight_write_gl_custom_texture(state, texture, 0, (void *)origin, (void *)extent,
                                       (void *)texels, sizeof texels));
  void *view = flight_create_gl_custom_texture_view(texture, 0, 1);
  CHECK(view != NULL);
  CHECK(flight_create_gl_custom_texture_view(texture, 0, 2) == NULL);
  void *sampler_descriptor = flight_create_gl_custom_sampler_descriptor(FILTER_NEAREST, ADDRESS_CLAMP);
  void *sampler = flight_create_gl_custom_sampler(state, sampler_descriptor);
  flight_free_gl_custom_sampler_descriptor(sampler_descriptor);
  CHECK(sampler != NULL);

  /* Outside a Flight pass there is no custom draw to open. */
  CHECK(flight_begin_gl_custom_draw(state) == NULL);

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(target != NULL && blue != NULL);
  void *pass = flight_begin_gl_render_pass(state, target, blue);
  flight_free_render_target_clear(blue);
  CHECK(pass != NULL);

  void *draw = flight_begin_gl_custom_draw(state);
  CHECK(draw != NULL);
  /* Commands are checked as they are recorded. */
  CHECK(!flight_draw_gl_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(flight_set_gl_custom_draw_pipeline(draw, pipeline));
  CHECK(!flight_set_gl_custom_draw_vertex_buffer(draw, 0, index_buffer, 0));
  CHECK(flight_set_gl_custom_draw_vertex_buffer(draw, 0, vertex_buffer, 0));
  CHECK(!flight_set_gl_custom_draw_index_buffer(draw, index_buffer, 7, 0));
  CHECK(flight_set_gl_custom_draw_index_buffer(draw, index_buffer, INDEX_UINT16, 0));
  CHECK(!flight_set_gl_custom_draw_uniform_buffer(draw, TINT_BINDING, uniform_buffer, 4, 16));
  CHECK(flight_set_gl_custom_draw_uniform_buffer(draw, TINT_BINDING, uniform_buffer, 0, 16));
  CHECK(flight_set_gl_custom_draw_texture(draw, IMAGE_UNIT, view, sampler));
  CHECK(!flight_set_gl_custom_draw_scissor_rect(draw, 0, 0, WIDTH + 1, HEIGHT));
  CHECK(flight_set_gl_custom_draw_scissor_rect(draw, 0, 0, WIDTH, HEIGHT / 2));
  CHECK(!flight_draw_gl_custom_indexed(draw, 8, 1, 0, 0, 0));
  CHECK(!flight_draw_gl_custom(draw, 5, 1, 0, 0));
  CHECK(flight_draw_gl_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(flight_set_gl_custom_draw_pipeline(draw, constant_pipeline));
  CHECK(!flight_set_gl_custom_draw_blend_constant(draw, 1.0f, NAN, 0.5f, 1.0f));
  CHECK(flight_set_gl_custom_draw_blend_constant(draw, 1.0f, 1.0f, 0.5f, 1.0f));
  CHECK(flight_set_gl_custom_draw_scissor_rect(draw, 0, HEIGHT / 2, WIDTH / 2, HEIGHT / 2));
  CHECK(flight_draw_gl_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(flight_end_gl_custom_draw(draw));
  /* An ended draw records and replays nothing more. */
  CHECK(!flight_draw_gl_custom_indexed(draw, 6, 1, 0, 0, 0));
  CHECK(!flight_end_gl_custom_draw(draw));
  flight_free_gl_custom_draw(draw);

  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);

  unsigned char frame[WIDTH * HEIGHT * 4];
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  /* Top half: the red texel tinted to half red on the left, the green texel on the right. */
  CHECK(pixel_is(frame, 2, 2, 128, 0, 0));
  CHECK(pixel_is(frame, WIDTH - 3, 2, 0, 255, 0));
  CHECK(pixel_is(frame, 2, HEIGHT / 2 - 1, 128, 0, 0));
  /* Bottom left: the blue clear scaled by the blend constant's blue channel. */
  CHECK(pixel_is(frame, 2, HEIGHT / 2, 0, 0, 128));
  CHECK(pixel_is(frame, WIDTH / 2 - 1, HEIGHT - 2, 0, 0, 128));
  /* Bottom right: both scissors kept Flight's clear. */
  CHECK(pixel_is(frame, WIDTH / 2, HEIGHT / 2, 0, 0, 255));
  CHECK(pixel_is(frame, WIDTH - 3, HEIGHT - 2, 0, 0, 255));
  CHECK(flight_present_sdl_host_gl(host));

  flight_free_gl_custom_sampler(sampler);
  flight_free_gl_custom_texture_view(view);
  flight_free_gl_custom_texture(texture);
  flight_free_gl_custom_buffer(uniform_buffer);
  flight_free_gl_custom_buffer(index_buffer);
  flight_free_gl_custom_buffer(vertex_buffer);
  flight_free_gl_custom_render_pipeline(constant_pipeline);
  flight_free_gl_custom_render_pipeline(pipeline);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi sdl gl custom draw: ok\n");
  return 0;
}
