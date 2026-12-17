/* A shape fill the mesh path cannot express is explained, recorded and warned about from strict C.
 *
 * The standard GL 2D preset registers no shape rasterizer. A red rectangle fill tessellates and draws
 * at columns 2..11; a gradient rectangle at columns 20..29 has no tessellated form, so it draws
 * nothing and the blue clear shows through. The caller can tell before drawing, from the command
 * stream alone: the tessellation explanation reports needs-rasterizer, blocked by a non-solid fill.
 * After drawing, the registry guard has recorded one ShapeRasterizer miss and written one Warn entry
 * to the caller's log state. An empty shape on the mesh-only renderer draws nothing by design and
 * reports neither.
 */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define WIDTH 32
#define HEIGHT 16

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* Codes are the declaration order of the Rust enums they cross as. */
enum { LOG_LEVEL_WARN = 2 };
enum { MISSES_COMPLETE = 0, MISSES_RECORDED = 1 };
enum { TESSELLATION_NEEDS_RASTERIZER = 0, TESSELLATION_TESSELLATES = 1 };
enum { BLOCKED_BY_NON_SOLID_FILL = 0, BLOCKED_BY_NONE = 2 };

static unsigned char frame[WIDTH * HEIGHT * 4];

/* The default framebuffer reads bottom-up, so row y of the window is row height - 1 - y. */
static const unsigned char *pixel_at(int x, int y) {
  return frame + ((HEIGHT - 1 - y) * WIDTH + x) * 4;
}

static bool is_rgb(int x, int y, unsigned char r, unsigned char g, unsigned char b) {
  const unsigned char *pixel = pixel_at(x, y);
  return pixel[0] == r && pixel[1] == g && pixel[2] == b;
}

/* Draws root into a blue target and reads it back into frame. */
static int draw_frame(FlightSdlGlHost *host, void *state, FlightNode *root) {
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *blue = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(target != NULL && proxies != NULL && blue != NULL);
  CHECK(flight_clear_gl_render_target(target, blue));
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, frame, sizeof frame));
  flight_free_render_target_clear(blue);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_gl_screen_render_target(target);
  return 0;
}

static size_t count_log_entries(void *memory, uint32_t level) {
  void *entries = flight_vec_log_entry_create();
  flight_get_memory_log_sink_entries(entries, memory);
  size_t count = 0;
  for (size_t index = 0; index < flight_vec_log_entry_len(entries); index++) {
    if (flight_get_log_entry_level(flight_vec_log_entry_get(entries, index)) == level) count++;
  }
  flight_vec_log_entry_free(entries);
  return count;
}

/* Explains a shape's own command stream with the default stroke lane. */
static int check_tessellation(FlightNode *shape, uint32_t status, uint32_t blocked_by) {
  void *commands = flight_get_shape_commands(shape);
  CHECK(commands != NULL);
  void *explanation = flight_explain_shape_tessellation(commands, -1);
  CHECK(explanation != NULL);
  CHECK(flight_get_shape_tessellation_explanation_status(explanation) == status);
  CHECK(flight_get_shape_tessellation_explanation_blocked_by(explanation) == blocked_by);
  flight_free_shape_tessellation_explanation(explanation);
  flight_vec_shape_command_token_free(commands);
  return 0;
}

/* Reads the state's recorded misses: their count, and that each is a ShapeRasterizer miss. */
static int check_misses(void *state, size_t expected) {
  void *explanation = flight_explain_gl_render_registries_misses(state);
  CHECK(explanation != NULL);
  size_t count = flight_get_render_registries_miss_explanation_misses_len(explanation);
  CHECK(count == expected);
  CHECK(flight_get_render_registries_miss_explanation_status(explanation) ==
        (expected == 0 ? MISSES_COMPLETE : MISSES_RECORDED));
  for (size_t index = 0; index < count; index++) {
    void *miss = flight_get_render_registries_miss_explanation_misses_at(explanation, index);
    CHECK(miss != NULL);
    CHECK(flight_get_render_registries_miss_registry(miss) ==
          (uint32_t)flight_get_render_registry_table_shape_rasterizer());
  }
  flight_free_render_registries_miss_explanation(explanation);
  return 0;
}

static FlightNode *create_rectangle_shape(double x) {
  FlightNode *shape = flight_create_shape();
  if (shape == NULL) return NULL;
  flight_register_default_shape_bounds_commands(flight_get_shape_bounds_state(shape));
  flight_set_node2d_x(shape, x);
  flight_set_node2d_y(shape, 3.0);
  return shape;
}

/* Creates a preset state whose registry guard warns into a fresh memory sink. */
static void *create_guarded_state(FlightSdlGlHost *host, void *log_state) {
  void *state_options = flight_gl_scene2d_render_preset();
  if (state_options == NULL) return NULL;
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  if (state == NULL) return NULL;
  flight_register_gl_standard_material(state);
  flight_enable_gl_render_registries_guards(state, log_state);
  return state;
}

int main(void) {
  void *options = flight_create_sdl_host_options("flight-ffi gl shape fill miss", WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi gl shape fill miss: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  void *log_state = flight_create_log_state();
  void *memory = flight_create_memory_log_sink(8);
  CHECK(log_state != NULL && memory != NULL);
  void *memory_sink = flight_get_memory_log_sink_sink(memory);
  flight_add_log_sink(log_state, memory_sink);
  flight_free_log_sink(memory_sink);

  void *state = create_guarded_state(host, log_state);
  CHECK(state != NULL);
  CHECK(flight_get_gl_shape_rasterizer(state) == NULL);

  FlightNode *root = flight_create_display_object();
  FlightNode *solid = create_rectangle_shape(2.0);
  FlightNode *gradient = create_rectangle_shape(20.0);
  CHECK(root != NULL && solid != NULL && gradient != NULL);
  flight_append_shape_begin_fill(solid, UINT32_C(0xff0000ff), 1.0);
  flight_append_shape_rectangle(solid, 0.0, 0.0, 10.0, 10.0);
  flight_append_shape_end_fill(solid);
  const uint32_t colors[2] = {0x00ff00ffu, 0xffff00ffu};
  const double alphas[2] = {1.0, 1.0};
  const double ratios[2] = {0.0, 255.0};
  void *identity = flight_create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
  CHECK(identity != NULL);
  flight_append_shape_begin_gradient_fill(gradient, 0u, (void *)colors, 2, (void *)alphas, 2,
                                          (void *)ratios, 2, identity, 0, 0, 0.0);
  flight_free_matrix(identity);
  flight_append_shape_rectangle(gradient, 0.0, 0.0, 10.0, 10.0);
  flight_append_shape_end_fill(gradient);
  flight_free_node(flight_add_node_child(root, solid));
  flight_free_node(flight_add_node_child(root, gradient));

  /* Before drawing, the command streams alone say which shape needs a rasterizer and why. */
  CHECK(check_tessellation(solid, TESSELLATION_TESSELLATES, BLOCKED_BY_NONE) == 0);
  CHECK(check_tessellation(gradient, TESSELLATION_NEEDS_RASTERIZER, BLOCKED_BY_NON_SOLID_FILL) == 0);
  CHECK(check_misses(state, 0) == 0);

  /* The solid fill draws; the gradient draws nothing, and that is recorded and warned once. */
  CHECK(draw_frame(host, state, root) == 0);
  CHECK(is_rgb(6, 8, 255, 0, 0));
  CHECK(is_rgb(24, 8, 0, 0, 255));
  CHECK(check_misses(state, 1) == 0);
  CHECK(count_log_entries(memory, LOG_LEVEL_WARN) == 1);
  CHECK(draw_frame(host, state, root) == 0);
  CHECK(check_misses(state, 1) == 0);
  CHECK(count_log_entries(memory, LOG_LEVEL_WARN) == 1);

  /* An empty shape on the mesh-only renderer has nothing to draw, which is not a miss. */
  flight_clear_memory_log_sink(memory);
  void *mesh_state = create_guarded_state(host, log_state);
  CHECK(mesh_state != NULL);
  FlightNode *empty_root = flight_create_display_object();
  FlightNode *empty = create_rectangle_shape(2.0);
  CHECK(empty_root != NULL && empty != NULL);
  char *shape_kind = flight_get_node_kind(empty);
  CHECK(shape_kind != NULL);
  flight_register_gl_node_renderer(mesh_state, shape_kind, flight_get_gl_mesh_shape_renderer());
  flight_free_string(shape_kind);
  flight_free_node(flight_add_node_child(empty_root, empty));
  CHECK(draw_frame(host, mesh_state, empty_root) == 0);
  CHECK(is_rgb(6, 8, 0, 0, 255));
  CHECK(check_misses(mesh_state, 0) == 0);
  CHECK(count_log_entries(memory, LOG_LEVEL_WARN) == 0);

  /* The same mesh-only state does report a gradient it cannot draw. */
  CHECK(draw_frame(host, mesh_state, root) == 0);
  CHECK(is_rgb(6, 8, 255, 0, 0));
  CHECK(is_rgb(24, 8, 0, 0, 255));
  CHECK(check_misses(mesh_state, 1) == 0);
  CHECK(count_log_entries(memory, LOG_LEVEL_WARN) == 1);

  flight_free_node(empty);
  flight_free_node(empty_root);
  flight_free_gl_render_state(mesh_state);
  flight_free_node(gradient);
  flight_free_node(solid);
  flight_free_node(root);
  flight_free_gl_render_state(state);
  flight_free_memory_log_sink(memory);
  flight_free_log_state_ref(log_state);
  flight_destroy_sdl_host(host);
  printf("flight-ffi gl shape fill miss: ok\n");
  return 0;
}
