/* Strict C proof for CustomShaderMaterial on a TriangleBatch: C registers a batch shader source by
 * key, builds the material (its key and a named uniform), publishes it as the node's 2D material,
 * binds a named texture built from a bitmap, and gives the batch a named per-vertex float stream.
 *
 * The fragment hook writes the stream into red, the uniform into green and the named texture's blue
 * at a fixed UV into blue, so the frame proves the stream reaches the program per vertex (a
 * left-to-right red ramp across the quad), the uniform by name (green at 0.5) and the named texture
 * sampled at an arbitrary coordinate (only its bottom-left texel is blue). The vertex hook tries to move every vertex to the clip origin; Flight
 * writes the position after the hook, so the quad must still cover exactly its own rectangle. A
 * second batch names a key with no registered source and must draw nothing, and the explain query
 * reports a different status for it before registration than after.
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
#define MAX_ELEMENTS 64
#define SHADER_KEY "c-custom-batch"

#if defined(FLIGHT_HOST_SDL)
#define LABEL "flight-ffi GL custom shader batch"
#define EXPLAIN(state, material, node) flight_explain_gl_custom_shader_batch(state, material, node)
#define EXPLANATION_STATUS(explanation) flight_get_gl_custom_shader_batch_explanation_status(explanation)
#define FREE_EXPLANATION(explanation) flight_free_gl_custom_shader_batch_explanation(explanation)
#define REGISTER(state) flight_register_gl_custom_batch_shader(state, SHADER_KEY, FRAGMENT, VERTEX)
#define REGISTER_BITMAP_TEXTURES(state) flight_register_gl_bitmap_texture_resolver(state)
static const char FRAGMENT[] =
    "uniform float u_level;\n"
    "vec4 flightCustomFragment(vec4 color) {\n"
    "  float blue = flightSampleTexture_tint(vec2(0.25, 0.75)).b;\n"
    "  return vec4(v_shade, u_level, blue, 1.0);\n"
    "}\n";
static const char VERTEX[] = "void flightCustomVertex() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }\n";
#else
#define LABEL "flight-ffi WGPU custom shader batch"
#define EXPLAIN(state, material, node) flight_explain_wgpu_custom_shader_batch(state, material, node)
#define EXPLANATION_STATUS(explanation) flight_get_wgpu_custom_shader_batch_explanation_status(explanation)
#define FREE_EXPLANATION(explanation) flight_free_wgpu_custom_shader_batch_explanation(explanation)
#define REGISTER(state) flight_register_wgpu_custom_batch_shader(state, SHADER_KEY, FRAGMENT, VERTEX)
#define REGISTER_BITMAP_TEXTURES(state) flight_register_wgpu_bitmap_texture_resolver(state)
static const char FRAGMENT[] =
    "fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f {\n"
    "  let blue = flightSampleTexture_tint(vec2f(0.25, 0.75)).b;\n"
    "  return vec4f(v.shade, custom.level.x, blue, 1.0);\n"
    "}\n";
static const char VERTEX[] = "fn flightCustomVertex(v : FlightVertex) -> FlightVertex {\n"
                             "  var out = v;\n"
                             "  out.position = vec4f(0.0, 0.0, 0.0, 1.0);\n"
                             "  return out;\n"
                             "}\n";
#endif

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, LABEL ": check failed at line %d: %s\n", __LINE__, #condition);            \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* A white background so every pixel either batch leaves alone has a known value. */
static const char BACKGROUND_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
    "</svg>";

/* The custom quad spans (8, 4)-(40, 16); the quad with no source spans (8, 20)-(40, 28). Each
 * carries the stream 0 on its left edge and 1 on its right. */
#define QUAD_LEFT 8
#define QUAD_RIGHT 40
static const float CUSTOM_POSITIONS[] = {8, 4, 40, 4, 40, 16, 8, 16};
static const float MISSING_POSITIONS[] = {8, 20, 40, 20, 40, 28, 8, 28};
static const uint32_t INDICES[] = {0, 1, 2, 0, 2, 3};
static const float SHADE[] = {0, 1, 1, 0};
static const float LEVEL = 0.5f;

/* The named texture: 2x2 opaque black but for its bottom-left texel, which is opaque blue, so only
 * UV (u < 0.5, v > 0.5) reads blue; the hook samples it at the centre of that texel. */
#define TINT_BLACK UINT32_C(0x000000ff)
#define TINT_BLUE UINT32_C(0x0000ffff)
static void *tint_bitmap;
static void *tint_source;
static void *tint_texture;

static bool create_tint_texture(void) {
  tint_bitmap = flight_create_bitmap(2, 2, (int64_t)TINT_BLACK);
  tint_source = tint_bitmap != NULL ? flight_bitmap_as_texture_source(tint_bitmap) : NULL;
  tint_texture = flight_create_texture(NULL);
  if (tint_bitmap == NULL || tint_source == NULL || tint_texture == NULL) {
    return false;
  }
  flight_set_bitmap_pixel(tint_bitmap, 0, 1, TINT_BLUE);
  flight_set_texture_source__texture(tint_texture, tint_source);
  return true;
}

static void free_tint_texture(void) {
  flight_free_texture_ref(tint_texture);
  flight_free_texture_source_ref(tint_source);
  flight_free_bitmap_ref(tint_bitmap);
}

/* The frame as packed 0xRRGGBBAA, row 0 at the top. */
static uint32_t frame[WIDTH * HEIGHT];

static uint32_t pixel_at(int x, int y) { return frame[y * WIDTH + x]; }

static bool near_channel(uint32_t actual, uint32_t expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

static bool near_rgb(uint32_t pixel, uint32_t r, uint32_t g, uint32_t b) {
  return near_channel(pixel >> 24, r) && near_channel((pixel >> 16) & 0xff, g) &&
         near_channel((pixel >> 8) & 0xff, b) && (pixel & 0xff) == 0xff;
}

/* Writes positions and indices through buffers as long as each setter's exact length. */
static bool fill_quad(FlightNode *batch, const float *positions) {
  size_t length = 0;
  float position_values[MAX_ELEMENTS] = {0};
  if (!flight_get_triangle_batch_positions(batch, NULL, 0, &length) || length > MAX_ELEMENTS ||
      length < 8) {
    return false;
  }
  for (size_t i = 0; i < 8; ++i) {
    position_values[i] = positions[i];
  }
  if (!flight_set_triangle_batch_positions(batch, position_values, length)) {
    return false;
  }
  uint32_t index_values[MAX_ELEMENTS] = {0};
  if (!flight_get_triangle_batch_indices(batch, NULL, 0, &length) || length > MAX_ELEMENTS ||
      length < 6) {
    return false;
  }
  for (size_t i = 0; i < 6; ++i) {
    index_values[i] = INDICES[i];
  }
  return flight_set_triangle_batch_indices(batch, index_values, length);
}

/* A material record naming shader_key with the level uniform; the caller owns it. */
static void *create_material(const char *shader_key) {
  void *material = flight_create_custom_shader_material();
  if (material == NULL || !flight_set_custom_shader_material_shader_key(material, shader_key) ||
      !flight_set_custom_shader_material_uniform(material, "level", (void *)&LEVEL, 1)) {
    flight_free_custom_shader_material(material);
    return NULL;
  }
  return material;
}

/* A quad batch carrying the shade stream; the caller owns it. */
static FlightNode *create_quad(const float *positions) {
  FlightNode *batch = flight_create_triangle_batch();
  if (batch == NULL) {
    return NULL;
  }
  flight_resize_triangle_batch(batch, 4, 6);
  if (!fill_quad(batch, positions) ||
      !flight_set_triangle_batch_attributes(batch, "shade", 1, (void *)SHADE, 4)) {
    flight_free_node(batch);
    return NULL;
  }
  return batch;
}

/* Publishes the record as the batch's 2D material; the record is consumed. */
static bool assign_material(FlightNode *batch, void *material) {
  void *shared = flight_publish_custom_shader_material(material);
  if (shared == NULL) {
    return false;
  }
  bool assigned = flight_set_node2d_material(batch, shared);
  flight_free_material2_d_ref(shared);
  return assigned;
}

static uint32_t explain_status(void *state, void *material, const FlightNode *batch) {
  void *explanation = EXPLAIN(state, material, batch);
  if (explanation == NULL) {
    return UINT32_MAX;
  }
  uint32_t status = EXPLANATION_STATUS(explanation);
  FREE_EXPLANATION(explanation);
  return status;
}

/* Registers the source between two explain queries, then builds the scene: the background, the
 * custom quad and the quad whose key has no source, appended to root in that order. */
static int build_scene(void *state, FlightNode *root, FlightNode **out_custom,
                       FlightNode **out_missing) {
  FlightNode *background = flight_create_scene2d_from_svg_document(BACKGROUND_SVG, NULL, NULL);
  FlightNode *custom = create_quad(CUSTOM_POSITIONS);
  FlightNode *missing = create_quad(MISSING_POSITIONS);
  void *custom_material = create_material(SHADER_KEY);
  void *missing_material = create_material("c-no-such-source");
  CHECK(background != NULL && custom != NULL && missing != NULL);
  CHECK(custom_material != NULL && missing_material != NULL);
  CHECK(create_tint_texture());
  CHECK(flight_set_custom_shader_material_texture(custom_material, "tint", tint_texture));

  uint32_t before = explain_status(state, custom_material, custom);
  REGISTER(state);
  uint32_t ready = explain_status(state, custom_material, custom);
  CHECK(before != UINT32_MAX && ready != UINT32_MAX && before != ready);
  /* The unregistered key still reports what the registered one did before registration. */
  CHECK(explain_status(state, missing_material, missing) == before);

  CHECK(assign_material(custom, custom_material));
  CHECK(assign_material(missing, missing_material));

  FlightNode *children[] = {background, custom, missing};
  for (size_t i = 0; i < 3; ++i) {
    FlightNode *added = flight_add_node_child(root, children[i]);
    CHECK(added != NULL);
    flight_free_node(added);
  }
  flight_free_node(background);
  *out_custom = custom;
  *out_missing = missing;
  return 0;
}

static int check_frame(void) {
  /* Outside both quads, and the origin the vertex hook aimed at, stay background. */
  CHECK(near_rgb(pixel_at(2, 2), 255, 255, 255));
  CHECK(near_rgb(pixel_at(44, 10), 255, 255, 255));
  CHECK(near_rgb(pixel_at(24, 18), 255, 255, 255));
  /* Every pixel of the custom quad is the red stream ramp with the green uniform and the named
   * texture's blue: the hook ran over exactly the quad's own rectangle. Pixel centres sit half a
   * pixel in. */
  for (int y = 4; y < 16; ++y) {
    for (int x = QUAD_LEFT; x < QUAD_RIGHT; ++x) {
      float shade = ((float)x + 0.5f - QUAD_LEFT) / (float)(QUAD_RIGHT - QUAD_LEFT);
      uint32_t red = (uint32_t)(shade * 255.0f + 0.5f);
      CHECK(near_rgb(pixel_at(x, y), red, 128, 255));
    }
  }
  /* The rows just outside the quad are untouched. */
  CHECK(near_rgb(pixel_at(24, 3), 255, 255, 255));
  CHECK(near_rgb(pixel_at(24, 16), 255, 255, 255));
  CHECK(near_rgb(pixel_at(7, 10), 255, 255, 255));
  CHECK(near_rgb(pixel_at(40, 10), 255, 255, 255));
  /* The batch whose key has no source draws nothing at all. */
  for (int y = 20; y < 28; ++y) {
    for (int x = QUAD_LEFT; x < QUAD_RIGHT; ++x) {
      CHECK(near_rgb(pixel_at(x, y), 255, 255, 255));
    }
  }
  return 0;
}

#if defined(FLIGHT_HOST_SDL)

static unsigned char rows[WIDTH * HEIGHT * 4];

int main(void) {
  void *host_options =
      flight_create_sdl_host_options("flight-ffi custom shader batch", WIDTH, HEIGHT, true);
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
  REGISTER_BITMAP_TEXTURES(state);
  char *kind = flight_get_triangle_batch_kind();
  CHECK(kind != NULL);
  flight_register_gl_node_renderer(state, kind,
                                   flight_get_gl_custom_shader_triangle_batch_renderer());
  flight_free_string(kind);

  FlightNode *root = flight_create_display_object();
  FlightNode *custom = NULL;
  FlightNode *missing = NULL;
  CHECK(root != NULL && build_scene(state, root, &custom, &missing) == 0);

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

  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_free_node(custom);
  flight_free_node(missing);
  flight_free_node(root);
  free_tint_texture();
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
  REGISTER_BITMAP_TEXTURES(state);
  char *kind = flight_get_triangle_batch_kind();
  CHECK(kind != NULL);
  flight_register_wgpu_node_renderer(state, kind,
                                     flight_get_wgpu_custom_shader_triangle_batch_renderer());
  flight_free_string(kind);

  FlightNode *root = flight_create_display_object();
  FlightNode *custom = NULL;
  FlightNode *missing = NULL;
  CHECK(root != NULL && build_scene(state, root, &custom, &missing) == 0);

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

  /* Destroying the state releases both batches' per-node buffers through the renderer. */
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(custom);
  flight_free_node(missing);
  flight_free_node(root);
  free_tint_texture();
  flight_destroy_headless_host(host);
  printf(LABEL ": ok\n");
  return 0;
}

#endif
