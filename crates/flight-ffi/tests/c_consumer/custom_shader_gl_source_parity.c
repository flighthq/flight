/* One custom effect source on GL and on wgpu, from strict C: the GLSL ES 3.00 fragment shader the
 * GL runner compiles is registered unchanged on both backends, and wgpu reflects its uniform and
 * bitmap layout from the source.
 *
 * Compiled with FLIGHT_PARITY_GL it draws through an SDL GL host and checks every pixel of the 8x8
 * result. Without it, against the headless wgpu host, it checks the reflected layout through the
 * bindings accessors, registers and applies the same source and uniforms, and checks the result is
 * published. Strict C has no read-back of a wgpu effect render texture; the real-adapter test
 * `wgpu_custom_shader_gl_source_test.rs` reads the same effect's wgpu pixels and holds them to the
 * same expected values as check_known_pixels below.
 *
 * The shader multiplies a white mask bitmap by a gain and tint, adds an offset vec2 and the fourth
 * entry of a five-float array (every other entry 0.9, so a wrong array stride reads 0.9), and adds a
 * quarter of the horizontal texture coordinate to red: red rises across each row, green and blue
 * are constant. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The native library's consumers define every service guard but the headless host's. */
#if !defined(FLIGHT_PARITY_GL) && !defined(FLIGHT_HOST_HEADLESS)
#define FLIGHT_HOST_HEADLESS 1
#endif

#include "flight_ffi.h"

#define SIZE 8

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static const char GL_SOURCE[] = "#version 300 es\n"
                                "precision highp float;\n"
                                "in vec2 v_texCoord;\n"
                                "uniform sampler2D u_texture0;\n"
                                "uniform sampler2D u_mask;\n"
                                "uniform float u_gain;\n"
                                "uniform vec2 u_offset;\n"
                                "uniform vec4 u_tint;\n"
                                "uniform float u_taps[5];\n"
                                "out vec4 o_color;\n"
                                "void main() {\n"
                                "  vec3 mask = texture(u_mask, v_texCoord).rgb;\n"
                                "  vec3 lit = mask * u_gain * u_tint.rgb + vec3(u_offset, u_taps[3]);\n"
                                "  o_color = vec4(lit + vec3(0.25 * v_texCoord.x, 0.0, 0.0), 1.0);\n"
                                "}\n";

static const float OFFSET[] = {0.1f, 0.3f};
static const float TINT[] = {0.4f, 0.2f, 0.6f, 1.0f};
static const float TAPS[] = {0.9f, 0.9f, 0.9f, 0.25f, 0.9f};

#ifdef FLIGHT_PARITY_GL
static unsigned char frame[SIZE * SIZE * 4];

/* (0.5 * 0.4 + 0.1 + 0.25 * (x + 0.5) / 8, 0.5 * 0.2 + 0.3, 0.5 * 0.6 + 0.25, 1) at every row. */
static int check_known_pixels(void) {
  int failures = 0;
  for (int y = 0; y < SIZE; y++) {
    for (int x = 0; x < SIZE; x++) {
      const unsigned char *pixel = frame + ((size_t)y * SIZE + (size_t)x) * 4;
      const double expected[4] = {(0.3 + 0.25 * (x + 0.5) / SIZE) * 255.0, 0.4 * 255.0,
                                  0.55 * 255.0, 255.0};
      for (int channel = 0; channel < 4; channel++) {
        if (abs((int)pixel[channel] - (int)(expected[channel] + 0.5)) > 2) {
          fprintf(stderr, "pixel %d,%d channel %d is %u, expected %.1f\n", x, y, channel,
                  pixel[channel], expected[channel]);
          failures++;
        }
      }
    }
  }
  return failures;
}
#endif

static void set_uniforms(void *effect) {
  flight_set_custom_shader_effect_uniform_number(effect, "u_gain", 0.5f);
  flight_set_custom_shader_effect_uniform_numbers(effect, "u_offset", (float *)OFFSET, 2);
  flight_set_custom_shader_effect_uniform_numbers(effect, "u_tint", (float *)TINT, 4);
  flight_set_custom_shader_effect_uniform_numbers(effect, "u_taps", (float *)TAPS, 5);
}

#ifdef FLIGHT_PARITY_GL

static int draw_effect(void) {
  void *options = flight_create_sdl_host_options("flight-ffi custom shader parity", SIZE, SIZE,
                                                 true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi custom shader gl source parity: skipped (%s)\n",
           reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));
  void *state_options = flight_gl_scene2d_render_preset();
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);

  void *source = flight_create_gl_velocity_target(state, SIZE, SIZE);
  void *destination = flight_create_gl_velocity_target(state, SIZE, SIZE);
  CHECK(source != NULL && destination != NULL);
  void *black = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(black != NULL && flight_clear_gl_render_target(source, black));
  flight_free_render_target_clear(black);

  void *custom = flight_create_custom_shader_effect();
  void *effect = flight_upcast_custom_shader_effect(custom);
  void *mask = flight_create_bitmap(1u, 1u, 0xffffffffu);
  CHECK(custom != NULL && effect != NULL && mask != NULL);
  CHECK(flight_set_custom_shader_effect_shader_key(custom, "flight.ffi.gl-source"));
  flight_set_custom_shader_effect_bitmap_input(custom, "u_mask", mask);
  set_uniforms(custom);
  flight_register_gl_custom_shader_source(state, "flight.ffi.gl-source", GL_SOURCE);
  flight_register_gl_effect(state, "flight.ffi.CustomShader",
                            flight_get_gl_custom_shader_effect_runner(),
                            flight_get_is_gl_custom_shader_effect_resolvable());
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CustomShader", source, destination,
                                           effect));

  /* GL reads bottom-up; the file is top-down. */
  unsigned char bottom_up[SIZE * SIZE * 4];
  CHECK(flight_read_gl_render_target_pixels(state, destination, 0, 0, SIZE, SIZE, bottom_up,
                                            sizeof bottom_up));
  for (int y = 0; y < SIZE; y++) {
    memcpy(frame + (size_t)y * SIZE * 4, bottom_up + (size_t)(SIZE - 1 - y) * SIZE * 4, SIZE * 4);
  }
  CHECK(check_known_pixels() == 0);

  flight_free_bitmap_ref(mask);
  flight_free_custom_shader_effect_ref(custom);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi custom shader gl source parity: ok\n");
  return 0;
}

#else

/* The registration reflects the bitmap input and each uniform at its std140 offset, and refuses
 * what it cannot serve with an explanation. */
static int verify_reflection(void) {
  char *refused = flight_explain_wgpu_custom_shader_gl_source("#version 450\nvoid main() {}\n");
  CHECK(refused != NULL && strstr(refused, "#version 300 es") != NULL);
  flight_free_string(refused);
  CHECK(flight_explain_wgpu_custom_shader_gl_source(GL_SOURCE) == NULL);
  CHECK(flight_get_wgpu_custom_shader_gl_bindings("broken") == NULL);
  void *bindings = flight_get_wgpu_custom_shader_gl_bindings(GL_SOURCE);
  CHECK(bindings != NULL);
  CHECK(flight_get_wgpu_custom_shader_effect_bindings_uniform_byte_size(bindings) == 112);
  CHECK(flight_get_wgpu_custom_shader_effect_bindings_uniforms_len(bindings) == 4);
  static const struct {
    const char *name;
    uint32_t offset, count, stride;
  } EXPECTED[] = {{"u_gain", 0, 1, 4}, {"u_offset", 8, 2, 4}, {"u_tint", 16, 4, 4},
                  {"u_taps", 32, 5, 16}};
  for (size_t i = 0; i < 4; i++) {
    void *uniform = flight_get_wgpu_custom_shader_effect_bindings_uniforms_at(bindings, i);
    CHECK(uniform != NULL);
    char *name = flight_get_wgpu_custom_shader_effect_uniform_binding_name(uniform);
    CHECK(name != NULL && strcmp(name, EXPECTED[i].name) == 0);
    flight_free_string(name);
    CHECK(flight_get_wgpu_custom_shader_effect_uniform_binding_byte_offset(uniform) ==
          EXPECTED[i].offset);
    CHECK(flight_get_wgpu_custom_shader_effect_uniform_binding_value_count(uniform) ==
          EXPECTED[i].count);
    CHECK(flight_get_wgpu_custom_shader_effect_uniform_binding_byte_stride(uniform) ==
          EXPECTED[i].stride);
  }
  flight_free_wgpu_custom_shader_effect_bindings(bindings);
  return 0;
}

static int draw_effect(void) {
  CHECK(verify_reflection() == 0);
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    printf("flight-ffi custom shader gl source parity: skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(host);
  CHECK(device != NULL);
  void *state_options = flight_create_wgpu_render_state_options();
  CHECK(state_options != NULL);
  CHECK(flight_set_wgpu_render_state_options_format(state_options, 0));
  void *state = flight_create_wgpu_render_state(device, state_options);
  flight_free_wgpu_render_state_options(state_options);
  CHECK(state != NULL);
  flight_register_wgpu_custom_shader_effect(state);
  CHECK(!flight_register_wgpu_custom_shader_gl_source(state, "flight.ffi.gl-source", "broken"));
  CHECK(flight_register_wgpu_custom_shader_gl_source(state, "flight.ffi.gl-source", GL_SOURCE));

  void *pool = flight_create_wgpu_render_texture_pool();
  void *descriptor = flight_create_render_target_descriptor();
  CHECK(pool != NULL && descriptor != NULL);
  flight_set_render_target_descriptor_width(descriptor, SIZE);
  flight_set_render_target_descriptor_height(descriptor, SIZE);
  void *source = flight_acquire_wgpu_render_texture(state, pool, descriptor);
  void *destination = flight_acquire_wgpu_render_texture(state, pool, descriptor);
  void *scratch = flight_acquire_wgpu_render_texture(state, pool, descriptor);
  flight_free_render_target_descriptor(descriptor);
  CHECK(source != NULL && destination != NULL && scratch != NULL);

  void *custom = flight_create_custom_shader_effect();
  void *effect = flight_upcast_custom_shader_effect(custom);
  void *mask = flight_create_bitmap(1u, 1u, 0xffffffffu);
  CHECK(custom != NULL && effect != NULL && mask != NULL);
  CHECK(flight_set_custom_shader_effect_shader_key(custom, "flight.ffi.gl-source"));
  flight_set_custom_shader_effect_bitmap_input(custom, "u_mask", mask);
  set_uniforms(custom);
  CHECK(flight_is_wgpu_effect_resolvable(state, effect));
  const void *effects[] = {effect};
  flight_begin_wgpu_frame(state);
  CHECK(flight_clear_wgpu_render_texture(device, state, pool, source));
  CHECK(flight_apply_wgpu_effects_to_render_texture(state, pool, source, destination, scratch,
                                                    effects, 1));
  CHECK(flight_is_wgpu_render_texture_ready(state, destination));
  flight_submit_wgpu_frame(state);

  flight_free_bitmap_ref(mask);
  flight_free_custom_shader_effect_ref(custom);
  flight_free_texture2_d_ref(source);
  flight_free_texture2_d_ref(destination);
  flight_free_texture2_d_ref(scratch);
  flight_destroy_wgpu_render_texture_pool(state, pool);
  flight_free_wgpu_render_texture_pool(pool);
  flight_free_wgpu_render_state(state);
  flight_destroy_headless_host(host);
  printf("flight-ffi custom shader gl source parity: ok\n");
  return 0;
}

#endif

int main(void) { return draw_effect(); }
