/* Strict C proof for the opt-in TriangleBatch renderer on a GPU backend: an SVG-imported shape
 * subtree draws first, a TriangleBatch next, and a second SVG subtree last, all under one root. The
 * batch carries an opaque green quad and a half-transparent blue quad, each split along its
 * diagonal into two triangles, drawn in that order with per-vertex colours in one draw.
 *
 * The frame then proves: the batch lands over the shape drawn before it and under the one drawn
 * after; the translucent quad composites over the green one in draw order; and every pixel of each
 * quad holds one exact value, so adjacent triangles leave no gap along their shared edge (the red
 * shape under the green quad would show through) and no doubled blend (the translucent quad would
 * darken along its diagonal). The precise hit test names the frontmost triangle at a point.
 *
 * Built with FLIGHT_HOST_SDL it renders through GL in an SDL window and reads the default
 * framebuffer; otherwise it renders through WGPU on the headless host and reads the screen target
 * back. Prints a skip line when no WGPU adapter exists. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "flight_ffi.h"

#define WIDTH 48
#define HEIGHT 32
#define TOLERANCE 3
#define MAX_ELEMENTS 256

#if defined(FLIGHT_HOST_SDL)
#define LABEL "flight-ffi GL triangle batch"
#else
#define LABEL "flight-ffi WGPU triangle batch"
#endif

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, LABEL ": check failed at line %d: %s\n", __LINE__, #condition);            \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* A white background and a red rectangle the green quad partly covers. */
static const char BEFORE_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
    "<rect x=\"4\" y=\"8\" width=\"8\" height=\"8\" fill=\"#ff0000\"/>"
    "</svg>";

/* A yellow rectangle over a corner of the translucent quad. */
static const char AFTER_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect x=\"28\" y=\"20\" width=\"8\" height=\"10\" fill=\"#ffff00\"/>"
    "</svg>";

/* The green quad spans (8, 4)-(24, 20) and the translucent quad (16, 12)-(32, 28). */
static const float POSITIONS[] = {8,  4,  24, 4,  24, 20, 8,  20,
                                  16, 12, 32, 12, 32, 28, 16, 28};
static const uint32_t INDICES[] = {0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7};
#define GREEN UINT32_C(0x00ff00ff)
#define CLEAR_BLUE UINT32_C(0x0000ff80)
static const uint32_t COLORS[] = {GREEN,      GREEN,      GREEN,      GREEN,
                                  CLEAR_BLUE, CLEAR_BLUE, CLEAR_BLUE, CLEAR_BLUE};

/* The frame as packed 0xRRGGBBAA, row 0 at the top. */
static uint32_t frame[WIDTH * HEIGHT];

static uint32_t pixel_at(int x, int y) { return frame[y * WIDTH + x]; }

static bool near_channel(uint32_t actual, uint32_t expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

/* Whether pixel's colour channels are each within TOLERANCE of r, g and b and it is opaque. */
static bool near_rgb(uint32_t pixel, uint32_t r, uint32_t g, uint32_t b) {
  return near_channel(pixel >> 24, r) && near_channel((pixel >> 16) & 0xff, g) &&
         near_channel((pixel >> 8) & 0xff, b) && (pixel & 0xff) == 0xff;
}

/* Writes count elements into the batch through a buffer as long as the setter's exact length,
 * padding past count with zeros. */
static bool fill_positions(FlightNode *batch) {
  size_t length = 0;
  float values[MAX_ELEMENTS] = {0};
  if (!flight_get_triangle_batch_positions(batch, NULL, 0, &length) || length > MAX_ELEMENTS ||
      length < sizeof(POSITIONS) / sizeof(POSITIONS[0])) {
    return false;
  }
  for (size_t i = 0; i < sizeof(POSITIONS) / sizeof(POSITIONS[0]); ++i) {
    values[i] = POSITIONS[i];
  }
  return flight_set_triangle_batch_positions(batch, values, length);
}

static bool fill_indices(FlightNode *batch) {
  size_t length = 0;
  uint32_t values[MAX_ELEMENTS] = {0};
  if (!flight_get_triangle_batch_indices(batch, NULL, 0, &length) || length > MAX_ELEMENTS ||
      length < sizeof(INDICES) / sizeof(INDICES[0])) {
    return false;
  }
  for (size_t i = 0; i < sizeof(INDICES) / sizeof(INDICES[0]); ++i) {
    values[i] = INDICES[i];
  }
  return flight_set_triangle_batch_indices(batch, values, length);
}

/* Colours are one per vertex slot of the batch's capacity. */
static bool fill_colors(FlightNode *batch) {
  size_t capacity = flight_get_triangle_batch_vertex_capacity(batch);
  uint32_t values[MAX_ELEMENTS] = {0};
  if (capacity > MAX_ELEMENTS || capacity < sizeof(COLORS) / sizeof(COLORS[0])) {
    return false;
  }
  for (size_t i = 0; i < sizeof(COLORS) / sizeof(COLORS[0]); ++i) {
    values[i] = COLORS[i];
  }
  return flight_set_triangle_batch_colors(batch, values, capacity);
}

/* Appends the SVG subtree, the batch and the second SVG subtree to root, in that order. */
static int build_scene(FlightNode *root, FlightNode **out_batch) {
  FlightNode *before = flight_create_scene2d_from_svg_document(BEFORE_SVG, NULL, NULL);
  FlightNode *batch = flight_create_triangle_batch();
  FlightNode *after = flight_create_scene2d_from_svg_document(AFTER_SVG, NULL, NULL);
  CHECK(before != NULL && batch != NULL && after != NULL);

  flight_resize_triangle_batch(batch, 8, 12);
  CHECK(flight_get_triangle_batch_vertex_count(batch) == 8);
  CHECK(flight_get_triangle_batch_index_count(batch) == 12);
  CHECK(fill_positions(batch) && fill_indices(batch) && fill_colors(batch));

  FlightNode *children[] = {before, batch, after};
  for (size_t i = 0; i < 3; ++i) {
    FlightNode *added = flight_add_node_child(root, children[i]);
    CHECK(added != NULL);
    flight_free_node(added);
  }
  flight_free_node(before);
  flight_free_node(after);
  *out_batch = batch;
  return 0;
}

static int check_frame(void) {
  /* The background, and the red shape where the batch leaves it. */
  CHECK(near_rgb(pixel_at(2, 2), 255, 255, 255));
  CHECK(near_rgb(pixel_at(6, 10), 255, 0, 0));
  /* The batch draws after the red shape, and the yellow shape after the batch. */
  CHECK(near_rgb(pixel_at(10, 10), 0, 255, 0));
  CHECK(near_rgb(pixel_at(30, 24), 255, 255, 0));
  /* The translucent quad composites over the green quad drawn before it in the same batch. */
  uint32_t over_green = pixel_at(20, 16);
  CHECK(near_rgb(over_green, 0, 127, 128));
  uint32_t over_white = pixel_at(28, 14);
  CHECK(near_rgb(over_white, 127, 127, 255));

  /* Every pixel of each quad holds one value: no gap along the green quad's diagonal over the red
   * shape and white background, and no doubled blend along the translucent quad's. */
  for (int y = 4; y < 20; ++y) {
    for (int x = 8; x < 24; ++x) {
      bool translucent = x >= 16 && y >= 12;
      CHECK(pixel_at(x, y) == (translucent ? over_green : GREEN));
    }
  }
  for (int y = 12; y < 28; ++y) {
    for (int x = 16; x < 32; ++x) {
      bool green = x < 24 && y < 20;
      bool yellow = x >= 28 && y >= 20;
      if (!green && !yellow) {
        CHECK(pixel_at(x, y) == over_white);
      }
    }
  }
  return 0;
}

static int check_hit_test(const FlightNode *batch) {
  /* The frontmost triangle wins where the quads overlap; edges count, empty space misses. */
  int32_t green = flight_hit_test_triangle_batch_point_xy(batch, 10.0, 10.0);
  CHECK(green == 0 || green == 1);
  int32_t overlap = flight_hit_test_triangle_batch_point_xy(batch, 20.0, 16.0);
  CHECK(overlap == 2 || overlap == 3);
  /* A corner only the first triangle owns hits it; the corner both share goes to the later one. */
  CHECK(flight_hit_test_triangle_batch_point_xy(batch, 24.0, 4.0) == 0);
  CHECK(flight_hit_test_triangle_batch_point_xy(batch, 8.0, 4.0) == 1);
  CHECK(flight_hit_test_triangle_batch_point_xy(batch, 40.0, 4.0) == -1);
  return 0;
}

#if defined(FLIGHT_HOST_SDL)

static unsigned char rows[WIDTH * HEIGHT * 4];

int main(void) {
  void *host_options =
      flight_create_sdl_host_options("flight-ffi triangle batch", WIDTH, HEIGHT, true);
  CHECK(host_options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(host_options);
  flight_free_sdl_host_options(host_options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, LABEL ": no SDL GL host: %s\n", reason);
    flight_free_string(reason);
    return 1;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  void *options = flight_gl_scene2d_render_preset();
  CHECK(options != NULL);
  void *state = flight_create_gl_render_state(host, options);
  flight_free_gl_render_state_options(options);
  CHECK(state != NULL);
  flight_register_gl_standard_material(state);
  char *kind = flight_get_triangle_batch_kind();
  CHECK(kind != NULL);
  flight_register_gl_node_renderer(state, kind, flight_get_gl_triangle_batch_renderer());
  flight_free_string(kind);

  FlightNode *root = flight_create_display_object();
  FlightNode *batch = NULL;
  CHECK(root != NULL && build_scene(root, &batch) == 0);

  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  CHECK(target != NULL);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  CHECK(proxies != NULL);
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  flight_free_gl_scene_2d_render_proxies(proxies);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, WIDTH, HEIGHT, rows, sizeof(rows)));
  /* The default framebuffer reads bottom-up. */
  for (int y = 0; y < HEIGHT; ++y) {
    for (int x = 0; x < WIDTH; ++x) {
      const unsigned char *p = rows + ((HEIGHT - 1 - y) * WIDTH + x) * 4;
      frame[y * WIDTH + x] = ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
                             ((uint32_t)p[2] << 8) | (uint32_t)p[3];
    }
  }
  CHECK(check_frame() == 0);
  CHECK(check_hit_test(batch) == 0);

  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_free_node(batch);
  flight_free_node(root);
  flight_destroy_sdl_host(host);
  printf(LABEL ": ok\n");
  return 0;
}

#else

int main(void) {
  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    printf(LABEL ": skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(host);
  void *target = flight_create_headless_host_render_target(host, WIDTH, HEIGHT);
  CHECK(device != NULL && target != NULL);
  void *state = flight_create_wgpu_render_state(device, NULL);
  CHECK(state != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);
  char *kind = flight_get_triangle_batch_kind();
  CHECK(kind != NULL);
  flight_register_wgpu_node_renderer(state, kind, flight_get_wgpu_triangle_batch_renderer());
  flight_free_string(kind);

  FlightNode *root = flight_create_display_object();
  FlightNode *batch = NULL;
  CHECK(root != NULL && build_scene(root, &batch) == 0);

  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(proxies != NULL);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);

  void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(bitmap != NULL);
  for (int y = 0; y < HEIGHT; ++y) {
    for (int x = 0; x < WIDTH; ++x) {
      frame[y * WIDTH + x] = flight_get_bitmap_pixel(bitmap, (uint32_t)x, (uint32_t)y);
    }
  }
  flight_free_bitmap_ref(bitmap);
  CHECK(check_frame() == 0);
  CHECK(check_hit_test(batch) == 0);

  /* Destroying the state releases the batch's per-node buffers through the renderer. */
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(batch);
  flight_free_node(root);
  flight_destroy_headless_host(host);
  printf(LABEL ": ok\n");
  return 0;
}

#endif
