/* Strict C offscreen render on the headless host: the scene is built through the generated
 * externs (a display-object root holding an SVG-imported shape subtree, offset through the node
 * transform), rendered on a render state over the device the host lends, into the render target
 * the host lends, and read back through the host's read-back of the SDK screen-target capture.
 *
 * usage: headless_render <scene.svg> <pixels.rgba>
 * Writes the read-back frame as width * height packed RGBA pixels, row by row, for the test that
 * renders the same scene through Rust to compare. Prints a skip line when no adapter exists. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define SCENE_WIDTH 48u
#define SCENE_HEIGHT 32u
#define SCENE_OFFSET_X 4.0
#define SCENE_OFFSET_Y 2.0
#define CUSTOM_DRAW_KIND "flight.ffi.WgpuCustomDraw"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

static char *read_text(const char *path) {
  FILE *file = fopen(path, "rb");
  if (file == NULL) {
    return NULL;
  }
  char *text = calloc(1, 65536);
  size_t length = text == NULL ? 0 : fread(text, 1, 65535, file);
  fclose(file);
  if (text != NULL && length == 0) {
    free(text);
    return NULL;
  }
  return text;
}

static const char CUSTOM_WGSL[] =
    "@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {"
    "  let p = array<vec2f, 6>(vec2f(-0.75, 0.75), vec2f(0.5, 0.75), vec2f(-0.75, -0.4),"
    "                          vec2f(-0.75, -0.4), vec2f(0.5, 0.75), vec2f(0.5, -0.4));"
    "  return vec4f(p[i], 0.0, 1.0);"
    "}"
    "@fragment fn fs_main() -> @location(0) vec4f { return vec4f(0.0, 0.0, 1.0, 1.0); }";

typedef struct WgpuCustomRendererProbe {
  void *state;
  FlightWgpuCustomDrawHandle *expired;
  FlightWgpuRenderPassHandle *flight_pass;
  unsigned calls;
  unsigned releases;
  bool drew;
  bool refused_invalid;
  bool refused_pass_end;
  bool refused_explicit_begin;
  bool refused_callback_end;
  bool release_refused_reentry;
} WgpuCustomRendererProbe;

static void draw_custom_wgpu(void *opaque, FlightWgpuCustomDrawHandle *draw) {
  WgpuCustomRendererProbe *probe = opaque;
  probe->calls++;
  probe->expired = draw;
  probe->refused_invalid = !flight_draw_wgpu_custom_triangles(draw, "this is invalid WGSL", 3);
  probe->refused_pass_end = !flight_end_wgpu_render_pass(probe->flight_pass);
  /* A callback cannot open an explicit draw, and its lent token is neither ended nor freed: the
   * free is a no-op, so the token still records below. */
  probe->refused_explicit_begin = flight_begin_wgpu_custom_draw(probe->flight_pass) == NULL;
  probe->refused_callback_end = !flight_end_wgpu_custom_draw(draw);
  flight_free_wgpu_custom_draw(draw);
  probe->drew = flight_draw_wgpu_custom_triangles(draw, CUSTOM_WGSL, 6);
}

static void release_custom_wgpu(void *opaque) {
  WgpuCustomRendererProbe *probe = opaque;
  probe->releases++;
  void *texture = flight_create_wgpu_texture_handle(probe->state, 1, 1, -1);
  probe->release_refused_reentry = texture == NULL;
  if (texture != NULL) {
    flight_free_wgpu_texture_handle(texture);
  }
}

static int verify_wgpu_custom_renderer(void *state, void *target) {
  static const char scene[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
      "<rect x=\"6\" y=\"4\" width=\"30\" height=\"18\" fill=\"#ff0000\"/>"
      "<rect x=\"24\" y=\"10\" width=\"16\" height=\"14\" fill=\"#00ff00\"/>"
      "</svg>";
  FlightNode *root = flight_create_scene2d_from_svg_document(scene, NULL, NULL);
  CHECK(root != NULL);
  FlightNode *custom = flight_get_node_child_at(root, 1);
  CHECK(custom != NULL && flight_set_node_kind(custom, CUSTOM_DRAW_KIND));
  WgpuCustomRendererProbe probe = {.state = state};
  CHECK(!flight_register_wgpu_custom_node_renderer(state, CUSTOM_DRAW_KIND, NULL, &probe,
                                                   release_custom_wgpu));
  CHECK(probe.releases == 0);
  CHECK(flight_register_wgpu_custom_node_renderer(state, CUSTOM_DRAW_KIND, draw_custom_wgpu, &probe,
                                                  release_custom_wgpu));
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(proxies != NULL);
  flight_enable_wgpu_clip_support(state);
  for (unsigned frame = 0; frame < 2; ++frame) {
    if (frame == 1) {
      void *circle = flight_create_clip_region_from_circle(18.0, 9.0, 5.0, 0.1);
      CHECK(circle != NULL && flight_set_node2d_clip(custom, circle));
      flight_free_clip_region_ref(circle);
    }
    CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
    CHECK(pass != NULL);
    probe.flight_pass = pass;
    CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
    CHECK(probe.calls == frame + 1 && probe.drew && probe.refused_invalid && probe.refused_pass_end);
    CHECK(probe.refused_explicit_begin && probe.refused_callback_end);
    CHECK(!flight_draw_wgpu_custom_triangles(probe.expired, CUSTOM_WGSL, 6));
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);

    void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
    CHECK(bitmap != NULL);
    CHECK(flight_get_bitmap_pixel(bitmap, 18, 9) == UINT32_C(0x0000ffff));
    CHECK(flight_get_bitmap_pixel(bitmap, 12, 9) ==
          (frame == 0 ? UINT32_C(0x0000ffff) : UINT32_C(0xffffffff)));
    CHECK(flight_get_bitmap_pixel(bitmap, 32, 18) == UINT32_C(0x00ff00ff));
    CHECK(flight_get_bitmap_pixel(bitmap, 38, 23) == UINT32_C(0x00ff00ff));
    CHECK(flight_get_bitmap_pixel(bitmap, 1, 1) == UINT32_C(0xffffffff));
    flight_free_bitmap_ref(bitmap);
  }
  flight_register_wgpu_node_renderer(state, CUSTOM_DRAW_KIND, flight_get_wgpu_shape_renderer());
  CHECK(probe.releases == 1 && probe.release_refused_reentry);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_node(custom);
  flight_free_node(root);
  return 0;
}

/* An explicit custom draw on a C-owned pass: while open it holds the pass, its commands land when
 * it ends, Flight's own drawing after the end lands where it should (its viewport, scissor and
 * stencil reference were restored), and a draw freed without an end discards its commands and
 * releases the pass. */
static int verify_wgpu_explicit_custom_draw(void *state, void *target) {
  static const char background[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
      "</svg>";
  static const char foreground[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect x=\"24\" y=\"10\" width=\"16\" height=\"14\" fill=\"#00ff00\"/>"
      "</svg>";
  FlightNode *under = flight_create_scene2d_from_svg_document(background, NULL, NULL);
  FlightNode *over = flight_create_scene2d_from_svg_document(foreground, NULL, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  void *over_proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(under != NULL && over != NULL && proxies != NULL && over_proxies != NULL);
  CHECK(flight_begin_wgpu_custom_draw(NULL) == NULL);
  CHECK(!flight_end_wgpu_custom_draw(NULL));
  flight_free_wgpu_custom_draw(NULL);

  for (unsigned frame = 0; frame < 2; ++frame) {
    bool ends = frame == 0;
    CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, under));
    CHECK(flight_prepare_wgpu_scene_2d_render(state, over_proxies, over));
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
    CHECK(pass != NULL && flight_render_wgpu_scene2d(pass, proxies, under, NULL));
    FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_draw(pass);
    CHECK(draw != NULL);
    /* The open draw holds its pass: a second draw, Flight's draws and the pass end are refused,
     * and a pass free is a no-op that leaves the pass usable once the draw closes. */
    CHECK(flight_begin_wgpu_custom_draw(pass) == NULL);
    CHECK(!flight_render_wgpu_scene2d(pass, proxies, under, NULL));
    CHECK(!flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    CHECK(!flight_draw_wgpu_custom_triangles(draw, "this is invalid WGSL", 3));
    CHECK(!flight_draw_wgpu_custom_triangles(draw, CUSTOM_WGSL, 4));
    CHECK(!flight_draw_wgpu_custom_triangles(draw, NULL, 6));
    CHECK(flight_draw_wgpu_custom_triangles(draw, CUSTOM_WGSL, 6));
    if (ends) {
      CHECK(flight_end_wgpu_custom_draw(draw));
      /* An ended token is a tombstone: it records nothing and ends once. */
      CHECK(!flight_end_wgpu_custom_draw(draw));
      CHECK(!flight_draw_wgpu_custom_triangles(draw, CUSTOM_WGSL, 6));
    }
    flight_free_wgpu_custom_draw(draw);
    flight_free_wgpu_custom_draw(draw);
    CHECK(!flight_end_wgpu_custom_draw(draw));
    CHECK(flight_render_wgpu_scene2d(pass, over_proxies, over, NULL));
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);

    void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
    CHECK(bitmap != NULL);
    uint32_t custom = ends ? UINT32_C(0x0000ffff) : UINT32_C(0xffffffff);
    CHECK(flight_get_bitmap_pixel(bitmap, 12, 9) == custom);
    CHECK(flight_get_bitmap_pixel(bitmap, 7, 5) == custom);
    CHECK(flight_get_bitmap_pixel(bitmap, 34, 20) == UINT32_C(0x00ff00ff));
    CHECK(flight_get_bitmap_pixel(bitmap, 38, 23) == UINT32_C(0x00ff00ff));
    CHECK(flight_get_bitmap_pixel(bitmap, 44, 28) == UINT32_C(0xffffffff));
    CHECK(flight_get_bitmap_pixel(bitmap, 1, 1) == UINT32_C(0xffffffff));
    flight_free_bitmap_ref(bitmap);
  }
  flight_free_wgpu_scene_2d_render_proxies(over_proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_node(over);
  flight_free_node(under);
  return 0;
}

static int verify_wgpu_vendor_blend_mode(void *state, void *target) {
  static const char mode[] = "flight.ffi.ReplacePixel";
  static const char scene[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect width=\"48\" height=\"32\" fill=\"#00ff00\"/>"
      "<rect x=\"6\" y=\"4\" width=\"20\" height=\"18\" fill=\"#ff0000\"/>"
      "</svg>";
  enum { FACTOR_ZERO = 0, FACTOR_ONE = 1, OPERATION_ADD = 0 };
  FlightNode *root = flight_create_scene2d_from_svg_document(scene, NULL, NULL);
  CHECK(root != NULL);
  FlightNode *foreground = flight_get_node_child_at(root, 1);
  CHECK(foreground != NULL && flight_set_node2d_blend_mode_key(foreground, mode));
  char *stored = flight_get_node2d_blend_mode_key(foreground);
  CHECK(stored != NULL && strcmp(stored, mode) == 0);
  flight_free_string(stored);
  CHECK(!flight_is_wgpu_blend_mode_supported(state, mode));
  char *explanation = flight_explain_wgpu_blend_mode(state, mode);
  CHECK(explanation != NULL && strstr(explanation, "using normal blending") != NULL);
  flight_free_string(explanation);

  void *keep_destination = flight_create_wgpu_blend_realization(
      FACTOR_ZERO, FACTOR_ONE, OPERATION_ADD, FACTOR_ZERO, FACTOR_ONE, OPERATION_ADD);
  void *copy_source = flight_create_wgpu_blend_realization(
      FACTOR_ONE, FACTOR_ZERO, OPERATION_ADD, FACTOR_ONE, FACTOR_ZERO, OPERATION_ADD);
  CHECK(keep_destination != NULL && copy_source != NULL);
  void *component =
      flight_create_wgpu_blend_component_realization(FACTOR_ZERO, FACTOR_ONE, OPERATION_ADD);
  CHECK(component != NULL);
  CHECK(flight_get_wgpu_blend_component_realization_src_factor(component) == FACTOR_ZERO);
  flight_free_wgpu_blend_component_realization(component);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(proxies != NULL && flight_prepare_wgpu_scene_2d_render(state, proxies, root));

  const uint32_t expected[] = {UINT32_C(0xff0000ff), UINT32_C(0x00ff00ff), UINT32_C(0xff0000ff)};
  for (size_t i = 0; i < sizeof expected / sizeof expected[0]; ++i) {
    if (i > 0) {
      flight_register_wgpu_blend_mode(state, mode, i == 1 ? keep_destination : copy_source);
      CHECK(flight_is_wgpu_blend_mode_supported(state, mode));
      CHECK(flight_explain_wgpu_blend_mode(state, mode) == NULL);
    }
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
    CHECK(pass != NULL && flight_render_wgpu_scene2d(pass, proxies, root, NULL));
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);

    void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
    CHECK(bitmap != NULL);
    CHECK(flight_get_bitmap_pixel(bitmap, 10, 8) == expected[i]);
    CHECK(flight_get_bitmap_pixel(bitmap, 2, 2) == UINT32_C(0x00ff00ff));
    flight_free_bitmap_ref(bitmap);
  }
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_blend_realization(copy_source);
  flight_free_wgpu_blend_realization(keep_destination);
  flight_free_node(foreground);
  flight_free_node(root);
  return 0;
}

typedef struct WgpuFrameBorrowProbe {
  void *owner;
  void *borrower;
  void *target;
  FlightWgpuRenderPassHandle *leaked_pass;
  unsigned calls;
  bool leak_pass;
} WgpuFrameBorrowProbe;

static bool use_borrowed_wgpu_frame(void *opaque, void *borrower) {
  WgpuFrameBorrowProbe *probe = opaque;
  probe->calls += 1;
  if (borrower != probe->borrower ||
      flight_create_wgpu_texture_handle(probe->owner, 1, 1, -1) != NULL ||
      flight_with_wgpu_frame_borrow(borrower, probe->owner, use_borrowed_wgpu_frame, probe)) {
    return false;
  }
  flight_submit_wgpu_frame(borrower);
  flight_free_wgpu_render_state(borrower);
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(borrower, probe->target, NULL);
  if (pass == NULL) {
    return false;
  }
  if (probe->leak_pass) {
    probe->leaked_pass = pass;
    return true;
  }
  bool ended = flight_end_wgpu_render_pass(pass);
  flight_free_wgpu_render_pass_handle(pass);
  return ended;
}

typedef struct WgpuRenderTextureLeaseProbe {
  void *device;
  void *state;
  void *target;
  void *pool;
  void *descriptors;
  void *descriptor;
  void *retained_texture;
  FlightWgpuRenderPassHandle *leaked_pass;
  unsigned calls;
  bool callback_result;
  bool leak_pass;
  bool cleared;
  bool nested_refused;
  bool teardown_refused;
  bool item_dimensions_match;
} WgpuRenderTextureLeaseProbe;

static bool inspect_wgpu_render_texture_leases(void *opaque, void *lease_list) {
  WgpuRenderTextureLeaseProbe *probe = opaque;
  probe->calls += 1;
  bool valid = flight_get_wgpu_render_texture_lease_list_len(lease_list) == 2;
  void *first = flight_get_wgpu_render_texture_lease_list_item(lease_list, 0);
  void *second = flight_get_wgpu_render_texture_lease_list_item(lease_list, 1);
  valid = valid && first != NULL && second != NULL;
  void *generic_texture = flight_texture2_d_ref_into_texture_ref(second);
  probe->item_dimensions_match = generic_texture != NULL &&
                                 flight_get_texture_width__texture(generic_texture) == 6 &&
                                 flight_get_texture_height__texture(generic_texture) == 4;
  flight_free_texture_ref(generic_texture);
  probe->cleared = first != NULL &&
                   flight_clear_wgpu_render_texture(probe->device, probe->state, probe->pool, first);
  probe->nested_refused = !flight_with_wgpu_render_textures(
      probe->state, probe->pool, probe->descriptors, inspect_wgpu_render_texture_leases, probe);

  flight_destroy_wgpu_render_texture_pool(probe->state, probe->pool);
  flight_free_wgpu_render_texture_pool(probe->pool);
  flight_submit_wgpu_frame(probe->state);
  flight_free_wgpu_render_state(probe->state);
  flight_release_wgpu_render_texture(probe->state, probe->pool, first);
  void *recycled = flight_acquire_wgpu_render_texture(probe->state, probe->pool, probe->descriptor);
  probe->teardown_refused = recycled != NULL &&
                            flight_clear_wgpu_render_texture(probe->device, probe->state, probe->pool,
                                                             recycled);
  flight_release_wgpu_render_texture(probe->state, probe->pool, recycled);
  flight_free_texture2_d_ref(recycled);

  if (probe->leak_pass) {
    probe->leaked_pass = flight_begin_wgpu_render_pass(probe->state, probe->target, NULL);
    valid = valid && probe->leaked_pass != NULL;
  }
  probe->retained_texture = first;
  flight_free_wgpu_render_texture_lease_list(lease_list);
  return probe->callback_result && valid && probe->cleared && probe->nested_refused &&
         probe->teardown_refused && probe->item_dimensions_match;
}

/* Register the resolver functions borrowed from the projected standard table, rather than calling
 * the convenience registrar. The three exported kind constants make the table membership and key
 * order observable to C; the function values remain process-static borrows owned by Rust. */
static bool register_projected_standard_wgpu_texture_resolvers(void *state) {
  char *expected[] = {flight_get_bitmap_texture_source_kind(),
                      flight_get_image_texture_source_kind(),
                      flight_get_render_target_texture_source_kind()};
  bool valid = state != NULL && flight_get_standard_wgpu_texture_resolvers_len() == 3 &&
               flight_get_standard_wgpu_texture_resolvers_key_at(3) == NULL &&
               flight_get_standard_wgpu_texture_resolvers_value_at(3) == NULL;
  for (size_t i = 0; i < 3; ++i) {
    char *kind = flight_get_standard_wgpu_texture_resolvers_key_at(i);
    void *resolver = flight_get_standard_wgpu_texture_resolvers_value_at(i);
    valid = valid && expected[i] != NULL && kind != NULL && resolver != NULL &&
            strcmp(kind, expected[i]) == 0;
    if (valid) {
      flight_register_wgpu_texture_resolver(state, kind, resolver);
    }
    flight_free_string(kind);
    flight_free_string(expected[i]);
  }
  return valid;
}

/* Resolve a real Bitmap source through the table C just registered. The resulting entry exposes
 * its one uploaded mip and source version; mutating the bitmap must publish a newer version through
 * a second dispatch, proving this is an observable GPU realization rather than table enumeration. */
static bool verify_projected_wgpu_bitmap_texture_resolver(void *state) {
  void *bitmap = flight_create_bitmap(2, 1, 0x10203040);
  void *source = flight_bitmap_as_texture_source(bitmap);
  void *texture = flight_create_texture(NULL);
  bool valid = bitmap != NULL && source != NULL && texture != NULL;
  if (valid) {
    flight_set_texture_source__texture(texture, source);
  }
  void *first = valid ? flight_resolve_wgpu_texture__texture(state, texture, -1, -1) : NULL;
  uint32_t first_version = 0;
  valid = valid && first != NULL && flight_get_wgpu_texture_entry_mip_level_count(first) == 1 &&
          flight_get_wgpu_texture_entry_version(first, &first_version);

  if (valid) {
    flight_set_bitmap_pixel(bitmap, 1, 0, 0xa0b0c0d0);
  }
  void *second = valid ? flight_resolve_wgpu_texture__texture(state, texture, -1, -1) : NULL;
  uint32_t second_version = 0;
  valid = valid && second != NULL && flight_get_wgpu_texture_entry_mip_level_count(second) == 1 &&
          flight_get_wgpu_texture_entry_version(second, &second_version) &&
          second_version > first_version;

  flight_free_wgpu_texture_entry_ref(second);
  flight_free_wgpu_texture_entry_ref(first);
  flight_free_texture_ref(texture);
  flight_free_texture_source_ref(source);
  flight_free_bitmap_ref(bitmap);
  return valid;
}

/* Descriptor-built native textures: a cube with its full chain takes a region upload into one face
 * and level and generates every face's chain; inconsistent descriptors, out-of-range uploads,
 * partial chains and a texture from another host's device are refused. Pixel content is proven by
 * the Rust read-back tests. */
static int verify_wgpu_texture_descriptors(void *state) {
  CHECK(flight_create_wgpu_texture_descriptor(0, 8) == NULL);
  void *descriptor = flight_create_wgpu_texture_descriptor(8, 8);
  CHECK(descriptor != NULL);
  CHECK(flight_set_wgpu_texture_descriptor_dimension(descriptor, 2));
  CHECK(flight_set_wgpu_texture_descriptor_format(descriptor, 0));
  CHECK(flight_set_wgpu_texture_descriptor_mip_level_count(descriptor, 0));
  CHECK(!flight_set_wgpu_texture_descriptor_dimension(descriptor, 5));
  /* 66 is past the code table. */
  CHECK(!flight_set_wgpu_texture_descriptor_format(descriptor, 66));
  CHECK(!flight_set_wgpu_texture_descriptor_depth_or_array_layers(descriptor, 0));
  /* A cube needs exactly 6 layers. */
  CHECK(flight_create_wgpu_texture(state, descriptor) == NULL);
  CHECK(flight_set_wgpu_texture_descriptor_depth_or_array_layers(descriptor, 6));
  void *cube = flight_create_wgpu_texture(state, descriptor);
  CHECK(cube != NULL);
  CHECK(flight_create_wgpu_texture(NULL, descriptor) == NULL);
  CHECK(flight_create_wgpu_texture(state, NULL) == NULL);
  /* 8x8 has a 4-level chain. */
  CHECK(flight_set_wgpu_texture_descriptor_mip_level_count(descriptor, 5));
  CHECK(flight_create_wgpu_texture(state, descriptor) == NULL);
  CHECK(flight_set_wgpu_texture_descriptor_mip_level_count(descriptor, 2));
  void *partial = flight_create_wgpu_texture(state, descriptor);
  CHECK(partial != NULL);
  flight_free_wgpu_texture_descriptor(descriptor);
  flight_free_wgpu_texture_descriptor(NULL);

  unsigned char face[4 * 4 * 4];
  for (size_t i = 0; i < sizeof face; i += 4) {
    face[i] = 200;
    face[i + 1] = 40;
    face[i + 2] = 10;
    face[i + 3] = 255;
  }
  const size_t n = sizeof face;
  CHECK(flight_write_wgpu_texture(state, cube, 1, 0, 0, 3, 4, 4, 1, face, n, 16, 4));
  CHECK(!flight_write_wgpu_texture(state, cube, 1, 1, 0, 3, 4, 4, 1, face, n, 16, 4));
  CHECK(!flight_write_wgpu_texture(state, cube, 0, 0, 0, 5, 4, 4, 2, face, n, 16, 4));
  CHECK(!flight_write_wgpu_texture(state, cube, 4, 0, 0, 0, 1, 1, 1, face, n, 4, 1));
  CHECK(!flight_write_wgpu_texture(state, cube, 1, 0, 0, 3, 4, 4, 1, face, n - 1, 16, 4));
  CHECK(!flight_write_wgpu_texture(state, cube, 1, 0, 0, 3, 4, 4, 1, NULL, n, 16, 4));
  CHECK(flight_generate_wgpu_texture_mipmaps(state, cube));
  CHECK(!flight_generate_wgpu_texture_mipmaps(state, partial));
  CHECK(!flight_generate_wgpu_texture_mipmaps(NULL, cube));

  FlightHeadlessHost *foreign_host = flight_create_headless_host(NULL);
  CHECK(foreign_host != NULL);
  void *foreign_state =
      flight_create_wgpu_render_state(flight_get_headless_host_wgpu_device(foreign_host), NULL);
  CHECK(foreign_state != NULL);
  CHECK(!flight_write_wgpu_texture(foreign_state, cube, 1, 0, 0, 3, 4, 4, 1, face, n, 16, 4));
  CHECK(!flight_generate_wgpu_texture_mipmaps(foreign_state, cube));
  flight_free_wgpu_render_state(foreign_state);
  flight_destroy_headless_host(foreign_host);

  flight_free_wgpu_texture_handle(partial);
  flight_free_wgpu_texture_handle(cube);
  CHECK(!flight_generate_wgpu_texture_mipmaps(state, cube));
  return 0;
}

static const char CUSTOM_RESOURCE_WGSL[] =
    "struct U { scale : vec2f, offset : vec2f, }\n"
    "@group(0) @binding(0) var<uniform> u : U;\n"
    "@group(0) @binding(1) var tex : texture_2d_array<f32>;\n"
    "@group(0) @binding(2) var samp : sampler;\n"
    "struct VOut {\n"
    "  @builtin(position) pos : vec4f,\n"
    "  @location(0) uv : vec2f,\n"
    "  @location(1) @interpolate(flat) layer : u32,\n"
    "  @location(2) @interpolate(flat) lod : f32,\n"
    "}\n"
    "@vertex fn vs(@location(0) corner : vec2f, @location(1) origin : vec2f,\n"
    "              @location(2) size : vec2f, @location(3) depth : f32,\n"
    "              @location(4) layer : u32, @location(5) lod : f32) -> VOut {\n"
    "  var out : VOut;\n"
    "  out.pos = vec4f((origin + corner * size) * u.scale + u.offset, depth, 1.0);\n"
    "  out.uv = corner;\n"
    "  out.layer = layer;\n"
    "  out.lod = lod;\n"
    "  return out;\n"
    "}\n"
    "@fragment fn fs(in : VOut) -> @location(0) vec4f {\n"
    "  return textureSampleLevel(tex, samp, in.uv, i32(in.layer), in.lod);\n"
    "}\n";

static void fill_texels(unsigned char *texels, size_t count, uint32_t rgba) {
  for (size_t i = 0; i < count; ++i) {
    texels[i * 4] = (unsigned char)(rgba >> 24);
    texels[i * 4 + 1] = (unsigned char)(rgba >> 16);
    texels[i * 4 + 2] = (unsigned char)(rgba >> 8);
    texels[i * 4 + 3] = (unsigned char)rgba;
  }
}

/* Caller-owned resources drawn inside an explicit custom draw: one indexed unit quad instanced
 * twice from a per-instance buffer, placed in pixels through a uniform read at a dynamic offset,
 * and textured from a 2D array at an explicit layer and level. The near quad (yellow: layer 1,
 * level 2, written after its chain was generated) is drawn before the far one (red: layer 0, the
 * generated level 1), so only the depth test keeps yellow where they overlap. Every resource handle
 * is freed before the draw ends; recorded commands keep their own references. The caller's
 * scissor stops short of a Flight rectangle drawn after the end, which lands only if Flight
 * restored its own scissor. Bad bindings, offsets, ranges and rectangles are refused. */
static int verify_wgpu_custom_draw_resources(void *state, void *target) {
  static const char after[] =
      "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
      "<rect x=\"38\" y=\"2\" width=\"8\" height=\"8\" fill=\"#00ff00\"/>"
      "</svg>";
  FlightNode *flight_after = flight_create_scene2d_from_svg_document(after, NULL, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(flight_after != NULL && proxies != NULL);

  void *texture_descriptor = flight_create_wgpu_texture_descriptor(4, 4);
  CHECK(texture_descriptor != NULL);
  CHECK(flight_set_wgpu_texture_descriptor_dimension(texture_descriptor, 1));
  CHECK(flight_set_wgpu_texture_descriptor_depth_or_array_layers(texture_descriptor, 2));
  CHECK(flight_set_wgpu_texture_descriptor_mip_level_count(texture_descriptor, 0));
  CHECK(flight_set_wgpu_texture_descriptor_format(texture_descriptor, 0));
  void *texture = flight_create_wgpu_texture(state, texture_descriptor);
  flight_free_wgpu_texture_descriptor(texture_descriptor);
  CHECK(texture != NULL);
  unsigned char texels[4 * 4 * 4];
  fill_texels(texels, 16, UINT32_C(0xff0000ff));
  CHECK(flight_write_wgpu_texture(state, texture, 0, 0, 0, 0, 4, 4, 1, texels, 64, 16, 4));
  fill_texels(texels, 16, UINT32_C(0x0000ffff));
  CHECK(flight_write_wgpu_texture(state, texture, 0, 0, 0, 1, 4, 4, 1, texels, 64, 16, 4));
  CHECK(flight_generate_wgpu_texture_mipmaps(state, texture));
  fill_texels(texels, 1, UINT32_C(0xffff00ff));
  CHECK(flight_write_wgpu_texture(state, texture, 2, 0, 0, 1, 1, 1, 1, texels, 4, 4, 1));

  /* 1 is a 2D-array view; a 2D view of 2 layers, code -1 and a missing level are refused. */
  FlightWgpuTextureView *view = flight_create_wgpu_texture_view(state, texture, 1, 0, 0, 0, 0);
  CHECK(view != NULL);
  CHECK(flight_create_wgpu_texture_view(state, texture, 0, 0, 0, 0, 0) == NULL);
  CHECK(flight_create_wgpu_texture_view(state, texture, -1, 0, 0, 0, 0) == NULL);
  CHECK(flight_create_wgpu_texture_view(state, texture, 1, 3, 1, 0, 0) == NULL);
  FlightWgpuSamplerDescriptor *sampler_descriptor = flight_create_wgpu_sampler_descriptor(0, 0);
  CHECK(sampler_descriptor != NULL);
  FlightWgpuSampler *sampler = flight_create_wgpu_sampler(state, sampler_descriptor);
  flight_free_wgpu_sampler_descriptor(sampler_descriptor);
  CHECK(sampler != NULL);
  CHECK(flight_create_wgpu_sampler_descriptor(2, 0) == NULL);
  FlightWgpuShaderModule *module = flight_create_wgpu_shader_module(state, CUSTOM_RESOURCE_WGSL);
  CHECK(module != NULL);
  CHECK(flight_create_wgpu_shader_module(state, "fn broken(") == NULL);

  float corners[] = {0.0f, 0.0f, 1.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f};
  uint16_t indices[] = {0, 1, 2, 0, 2, 3};
  struct {
    float origin[2], size[2], depth;
    uint32_t layer;
    float lod, pad;
  } instances[2] = {{{4.0f, 4.0f}, {16.0f, 16.0f}, 0.2f, 1, 2.0f, 0.0f},
                    {{12.0f, 8.0f}, {20.0f, 16.0f}, 0.8f, 0, 1.0f, 0.0f}};
  float uniforms[128] = {0};
  uniforms[64] = 2.0f / 48.0f;
  uniforms[65] = -2.0f / 32.0f;
  uniforms[66] = -1.0f;
  uniforms[67] = 1.0f;
  FlightWgpuBuffer *corner_buffer = flight_create_wgpu_buffer(state, sizeof corners, 1);
  FlightWgpuBuffer *index_buffer = flight_create_wgpu_buffer(state, sizeof indices, 2);
  FlightWgpuBuffer *instance_buffer = flight_create_wgpu_buffer(state, sizeof instances, 1);
  FlightWgpuBuffer *uniform_buffer = flight_create_wgpu_buffer(state, sizeof uniforms, 4);
  CHECK(corner_buffer != NULL && index_buffer != NULL && instance_buffer != NULL &&
        uniform_buffer != NULL);
  CHECK(flight_create_wgpu_buffer(state, 6, 1) == NULL);
  CHECK(flight_create_wgpu_buffer(state, 16, 16) == NULL);
  CHECK(flight_write_wgpu_buffer(state, corner_buffer, 0, (uint8_t *)corners, sizeof corners));
  CHECK(flight_write_wgpu_buffer(state, index_buffer, 0, (uint8_t *)indices, sizeof indices));
  CHECK(flight_write_wgpu_buffer(state, instance_buffer, 0, (uint8_t *)instances,
                                 sizeof instances));
  CHECK(flight_write_wgpu_buffer(state, uniform_buffer, 0, (uint8_t *)uniforms,
                                 sizeof uniforms));
  CHECK(!flight_write_wgpu_buffer(state, corner_buffer, 4, (uint8_t *)corners,
                                  sizeof corners));

  FlightWgpuBindGroupLayoutDescriptor *layout_descriptor =
      flight_create_wgpu_bind_group_layout_descriptor();
  CHECK(layout_descriptor != NULL);
  CHECK(flight_append_wgpu_bind_group_layout_buffer(layout_descriptor, 0, 1, false, true));
  CHECK(flight_append_wgpu_bind_group_layout_texture(layout_descriptor, 1, 2, 1));
  CHECK(flight_append_wgpu_bind_group_layout_sampler(layout_descriptor, 2, 2, true));
  CHECK(!flight_append_wgpu_bind_group_layout_sampler(layout_descriptor, 3, 4, true));
  FlightWgpuBindGroupLayout *layout = flight_create_wgpu_bind_group_layout(state, layout_descriptor);
  flight_free_wgpu_bind_group_layout_descriptor(layout_descriptor);
  CHECK(layout != NULL);

  FlightWgpuBindGroupDescriptor *group_descriptor = flight_create_wgpu_bind_group_descriptor(layout);
  CHECK(group_descriptor != NULL);
  CHECK(flight_append_wgpu_bind_group_buffer(group_descriptor, 0, uniform_buffer, 0, 16));
  CHECK(flight_append_wgpu_bind_group_texture_view(group_descriptor, 1, view));
  /* A group missing a binding is refused. */
  CHECK(flight_create_wgpu_bind_group(state, group_descriptor) == NULL);
  CHECK(flight_append_wgpu_bind_group_sampler(group_descriptor, 2, sampler));
  FlightWgpuBindGroup *group = flight_create_wgpu_bind_group(state, group_descriptor);
  flight_free_wgpu_bind_group_descriptor(group_descriptor);
  CHECK(group != NULL);
  /* A vertex-only buffer cannot back a uniform binding. */
  group_descriptor = flight_create_wgpu_bind_group_descriptor(layout);
  CHECK(flight_append_wgpu_bind_group_buffer(group_descriptor, 0, corner_buffer, 0, 16));
  CHECK(flight_append_wgpu_bind_group_texture_view(group_descriptor, 1, view));
  CHECK(flight_append_wgpu_bind_group_sampler(group_descriptor, 2, sampler));
  CHECK(flight_create_wgpu_bind_group(state, group_descriptor) == NULL);
  flight_free_wgpu_bind_group_descriptor(group_descriptor);

  FlightWgpuRenderPipelineDescriptor *pipeline_descriptor =
      flight_create_wgpu_render_pipeline_descriptor(module, "vs", "fs");
  CHECK(pipeline_descriptor != NULL);
  CHECK(flight_append_wgpu_render_pipeline_bind_group_layout(pipeline_descriptor, layout));
  CHECK(flight_append_wgpu_render_pipeline_vertex_buffer(pipeline_descriptor, 8, 0));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 1, 0, 0));
  CHECK(!flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 1, 4, 9));
  CHECK(flight_append_wgpu_render_pipeline_vertex_buffer(pipeline_descriptor, 32, 1));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 1, 0, 1));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 1, 8, 2));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 0, 16, 3));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 5, 20, 4));
  CHECK(flight_append_wgpu_render_pipeline_vertex_attribute(pipeline_descriptor, 0, 24, 5));
  CHECK(flight_set_wgpu_render_pipeline_depth(pipeline_descriptor, true, 1));
  CHECK(flight_set_wgpu_render_pipeline_primitive(pipeline_descriptor, 0, 0, 0));
  /* Hosts request immediate data whenever the adapter offers it, so either answer is the device's. */
  char *support = flight_explain_wgpu_immediate_data(state, 4);
  CHECK(support != NULL);
  bool immediates = strcmp(support, "available") == 0;
  CHECK(immediates || strcmp(support, "feature-unavailable") == 0);
  flight_free_string(support);
  CHECK(!flight_set_wgpu_render_pipeline_immediate_size(pipeline_descriptor, 2));
  CHECK(flight_set_wgpu_render_pipeline_immediate_size(pipeline_descriptor, 4));
  CHECK(flight_set_wgpu_render_pipeline_blend(pipeline_descriptor, 0));
  CHECK(!flight_set_wgpu_render_pipeline_depth(pipeline_descriptor, true, 8));

  void *clear = flight_create_render_target_clear_color(1.0f, 1.0f, 1.0f, 1.0f);
  CHECK(clear != NULL && flight_set_render_target_clear_depth(clear, 1.0f) &&
        flight_set_render_target_clear_stencil(clear, 0));
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, flight_after));
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
  flight_free_render_target_clear(clear);
  CHECK(pass != NULL);
  FlightWgpuCustomDrawHandle *draw = flight_begin_wgpu_custom_draw(pass);
  CHECK(draw != NULL);
  FlightWgpuRenderPipeline *sized =
      flight_create_wgpu_custom_draw_render_pipeline(draw, pipeline_descriptor);
  CHECK((sized != NULL) == immediates);
  flight_free_wgpu_render_pipeline(sized);
  CHECK(flight_set_wgpu_render_pipeline_immediate_size(pipeline_descriptor, 0));
  FlightWgpuRenderPipeline *pipeline =
      flight_create_wgpu_custom_draw_render_pipeline(draw, pipeline_descriptor);
  CHECK(pipeline != NULL);
  CHECK(flight_create_wgpu_custom_draw_render_pipeline(NULL, pipeline_descriptor) == NULL);
  flight_free_wgpu_render_pipeline_descriptor(pipeline_descriptor);

  /* Nothing draws until a pipeline, its bind group and every vertex buffer it reads are set. */
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 6, 2, 0, 0, 0));
  CHECK(!flight_set_wgpu_custom_draw_pipeline(draw, (FlightWgpuRenderPipeline *)group));
  CHECK(flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  uint8_t immediate[4] = {0};
  CHECK(!flight_set_wgpu_custom_draw_immediates(draw, 0, NULL, sizeof immediate));
  CHECK(!flight_set_wgpu_custom_draw_immediates(draw, 0, immediate, sizeof immediate));
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 6, 2, 0, 0, 0));
  uint32_t no_offsets[1] = {0};
  uint32_t unaligned[1] = {4};
  uint32_t outside[1] = {512};
  uint32_t second[1] = {256};
  CHECK(!flight_set_wgpu_custom_draw_bind_group(draw, 0, group, NULL, 0));
  CHECK(!flight_set_wgpu_custom_draw_bind_group(draw, 0, group, unaligned, 1));
  CHECK(!flight_set_wgpu_custom_draw_bind_group(draw, 0, group, outside, 1));
  CHECK(flight_set_wgpu_custom_draw_bind_group(draw, 0, group, no_offsets, 1));
  CHECK(flight_set_wgpu_custom_draw_bind_group(draw, 0, group, second, 1));
  CHECK(!flight_set_wgpu_custom_draw_vertex_buffer(draw, 0, uniform_buffer, 0));
  CHECK(!flight_set_wgpu_custom_draw_vertex_buffer(draw, 0, corner_buffer, 2));
  CHECK(flight_set_wgpu_custom_draw_vertex_buffer(draw, 0, corner_buffer, 0));
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 6, 2, 0, 0, 0));
  CHECK(flight_set_wgpu_custom_draw_vertex_buffer(draw, 1, instance_buffer, 0));
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 6, 2, 0, 0, 0));
  CHECK(!flight_set_wgpu_custom_draw_index_buffer(draw, corner_buffer, 0, 0));
  CHECK(!flight_set_wgpu_custom_draw_index_buffer(draw, index_buffer, 2, 0));
  CHECK(flight_set_wgpu_custom_draw_index_buffer(draw, index_buffer, 0, 0));
  /* Reads past the 6 indices or the 2 instances are refused. */
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 7, 2, 0, 0, 0));
  CHECK(!flight_draw_wgpu_custom_indexed(draw, 6, 3, 0, 0, 0));
  CHECK(!flight_draw_wgpu_custom(draw, 5, 2, 0, 0));
  CHECK(!flight_set_wgpu_custom_draw_viewport(draw, 0.0f, 0.0f, 49.0f, 32.0f, 0.0f, 1.0f));
  CHECK(!flight_set_wgpu_custom_draw_viewport(draw, 0.0f, 0.0f, 48.0f, 32.0f, 0.6f, 0.5f));
  CHECK(flight_set_wgpu_custom_draw_viewport(draw, 0.0f, 0.0f, 48.0f, 32.0f, 0.0f, 1.0f));
  CHECK(!flight_set_wgpu_custom_draw_scissor_rect(draw, 40, 0, 9, 32));
  CHECK(flight_set_wgpu_custom_draw_scissor_rect(draw, 0, 0, 36, 32));
  CHECK(flight_draw_wgpu_custom_indexed(draw, 6, 2, 0, 0, 0));

  flight_free_wgpu_render_pipeline(pipeline);
  flight_free_wgpu_bind_group(group);
  flight_free_wgpu_bind_group_layout(layout);
  flight_free_wgpu_buffer(uniform_buffer);
  flight_free_wgpu_buffer(instance_buffer);
  flight_free_wgpu_buffer(index_buffer);
  flight_free_wgpu_buffer(corner_buffer);
  flight_free_wgpu_shader_module(module);
  flight_free_wgpu_sampler(sampler);
  flight_free_wgpu_texture_view(view);
  flight_free_wgpu_texture_handle(texture);
  CHECK(!flight_set_wgpu_custom_draw_pipeline(draw, pipeline));
  CHECK(flight_end_wgpu_custom_draw(draw));
  flight_free_wgpu_custom_draw(draw);
  CHECK(flight_render_wgpu_scene2d(pass, proxies, flight_after, NULL));
  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);

  void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(bitmap != NULL);
  CHECK(flight_get_bitmap_pixel(bitmap, 8, 8) == UINT32_C(0xffff00ff));
  CHECK(flight_get_bitmap_pixel(bitmap, 16, 14) == UINT32_C(0xffff00ff));
  CHECK(flight_get_bitmap_pixel(bitmap, 26, 18) == UINT32_C(0xff0000ff));
  CHECK(flight_get_bitmap_pixel(bitmap, 16, 22) == UINT32_C(0xff0000ff));
  CHECK(flight_get_bitmap_pixel(bitmap, 42, 6) == UINT32_C(0x00ff00ff));
  CHECK(flight_get_bitmap_pixel(bitmap, 40, 28) == UINT32_C(0xffffffff));
  CHECK(flight_get_bitmap_pixel(bitmap, 2, 28) == UINT32_C(0xffffffff));
  flight_free_bitmap_ref(bitmap);

  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_node(flight_after);
  return 0;
}

int main(int argc, char **argv) {
  CHECK(argc == 3);
  char *svg = read_text(argv[1]);
  CHECK(svg != NULL);

  FlightHeadlessHost *host = flight_create_headless_host(NULL);
  if (host == NULL) {
    free(svg);
    printf("flight-ffi headless render: skipped (no adapter)\n");
    return 0;
  }
  void *device = flight_get_headless_host_wgpu_device(host);
  void *target = flight_create_headless_host_render_target(host, SCENE_WIDTH, SCENE_HEIGHT);
  CHECK(device != NULL && target != NULL);

  void *state_options = flight_create_wgpu_render_state_options();
  CHECK(state_options != NULL);
  CHECK(flight_set_wgpu_render_state_options_format(state_options, 0));
  void *state = flight_create_wgpu_render_state(device, state_options);
  flight_free_wgpu_render_state_options(state_options);
  CHECK(state != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);
  CHECK(register_projected_standard_wgpu_texture_resolvers(state));
  CHECK(verify_projected_wgpu_bitmap_texture_resolver(state));

  /* One pool owns all three canonical RenderTexture leases. An unready source is an ordinary
   * negative result; the narrow clear helper then resolves the live host device token, verifies
   * pool ownership and records a real transparent render pass. The registered blur must publish a
   * sampleable destination, while a mutable alias is refused before the SDK sees it. */
  void *effect_texture_pool = flight_create_wgpu_render_texture_pool();
  void *effect_texture_descriptor = flight_create_render_target_descriptor();
  CHECK(effect_texture_pool != NULL && effect_texture_descriptor != NULL);
  flight_set_render_target_descriptor_width(effect_texture_descriptor, 8.0);
  flight_set_render_target_descriptor_height(effect_texture_descriptor, 8.0);
  void *effect_source =
      flight_acquire_wgpu_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  void *effect_dest =
      flight_acquire_wgpu_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  void *effect_scratch =
      flight_acquire_wgpu_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  flight_free_render_target_descriptor(effect_texture_descriptor);
  CHECK(effect_source != NULL && effect_dest != NULL && effect_scratch != NULL);

  /* The open Effect carrier crosses as the same owned EffectRef used by effect chains. The real
   * host-bound texture resolver refuses an absent or unready map, then accepts that exact pool
   * texture after a real clear pass publishes it. The kind registry delegates to the same result. */
  void *bitmap_displacement = flight_create_bitmap_displacement_effect();
  void *bitmap_displacement_effect =
      flight_upcast_bitmap_displacement_effect(bitmap_displacement);
  CHECK(bitmap_displacement != NULL && bitmap_displacement_effect != NULL);
  flight_register_wgpu_bitmap_displacement_effect(state);
  CHECK(!flight_is_wgpu_bitmap_displacement_effect_resolvable(state, NULL));
  CHECK(!flight_is_wgpu_effect_resolvable(state, NULL));
  CHECK(!flight_is_wgpu_bitmap_displacement_effect_resolvable(
      state, bitmap_displacement_effect));
  CHECK(!flight_is_wgpu_effect_resolvable(state, bitmap_displacement_effect));
  CHECK(flight_set_bitmap_displacement_effect_map(bitmap_displacement, effect_source));
  CHECK(!flight_is_wgpu_bitmap_displacement_effect_resolvable(
      state, bitmap_displacement_effect));
  CHECK(!flight_is_wgpu_effect_resolvable(state, bitmap_displacement_effect));

  void *blur = flight_create_blur_effect();
  CHECK(blur != NULL);
  CHECK(flight_set_blur_effect_blur_x(blur, 1.0));
  CHECK(flight_set_blur_effect_blur_y(blur, 1.0));
  void *blur_effect = flight_upcast_blur_effect(blur);
  CHECK(blur_effect != NULL);
  const void *effects[] = {blur_effect};
  flight_register_wgpu_blur_effect(state);
  CHECK(!flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_dest, effect_scratch, effects, 1));

  FlightHeadlessHost *foreign_host = flight_create_headless_host(NULL);
  CHECK(foreign_host != NULL);
  void *foreign_device = flight_get_headless_host_wgpu_device(foreign_host);
  CHECK(foreign_device != NULL);
  CHECK(!flight_clear_wgpu_render_texture(foreign_device, state, effect_texture_pool,
                                           effect_source));
  flight_destroy_headless_host(foreign_host);
  CHECK(!flight_clear_wgpu_render_texture(foreign_device, state, effect_texture_pool,
                                           effect_source));
  flight_begin_wgpu_frame(state);
  CHECK(flight_clear_wgpu_render_texture(device, state, effect_texture_pool, effect_source));
  CHECK(flight_is_wgpu_bitmap_displacement_effect_resolvable(
      state, bitmap_displacement_effect));
  CHECK(flight_is_wgpu_effect_resolvable(state, bitmap_displacement_effect));
  CHECK(!flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_source, effect_scratch, effects, 1));
  CHECK(flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_dest, effect_scratch, effects, 1));
  CHECK(flight_is_wgpu_render_texture_ready(state, effect_dest));
  void *effect_dest_explanation = flight_explain_wgpu_render_texture(state, effect_dest);
  CHECK(effect_dest_explanation != NULL);
  CHECK(flight_get_wgpu_render_texture_explanation_status(effect_dest_explanation) == 0);
  CHECK(flight_get_wgpu_render_texture_explanation_width(effect_dest_explanation) == 8);
  CHECK(flight_get_wgpu_render_texture_explanation_height(effect_dest_explanation) == 8);
  flight_free_wgpu_render_texture_explanation(effect_dest_explanation);
  flight_submit_wgpu_frame(state);
  CHECK(flight_set_bitmap_displacement_effect_map(bitmap_displacement, NULL));
  CHECK(!flight_is_wgpu_bitmap_displacement_effect_resolvable(
      state, bitmap_displacement_effect));
  CHECK(!flight_is_wgpu_effect_resolvable(state, bitmap_displacement_effect));

  void *custom_shader = flight_create_custom_shader_effect();
  void *custom_shader_effect = flight_upcast_custom_shader_effect(custom_shader);
  void *custom_bindings = flight_create_wgpu_custom_shader_effect_bindings(16);
  CHECK(custom_shader != NULL && custom_shader_effect != NULL && custom_bindings != NULL);
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.wgpu-effect"));
  flight_register_wgpu_custom_shader_effect(state);
  CHECK(!flight_is_wgpu_effect_resolvable(state, custom_shader_effect));
  flight_set_wgpu_custom_shader_effect_bitmap_binding(custom_bindings, "mask");
  flight_set_wgpu_custom_shader_effect_uniform_binding(custom_bindings, "gain", 0, 1, 4);
  flight_set_wgpu_custom_shader_effect_uniform_binding(custom_bindings, "weights", 8, 2, 4);
  CHECK(flight_register_wgpu_custom_shader_source(
      state, "flight.ffi.wgpu-effect",
      "struct Uniforms { gain: f32, weights: vec2f, }\n"
      "@group(0) @binding(0) var<uniform> uniforms: Uniforms;\n"
      "@group(1) @binding(0) var scene: texture_2d<f32>;\n"
      "@group(1) @binding(1) var scene_sampler: sampler;\n"
      "@group(1) @binding(2) var mask: texture_2d<f32>;\n"
      "@group(1) @binding(3) var mask_sampler: sampler;\n"
      "@fragment fn main(@location(0) uv: vec2f) -> @location(0) vec4f {\n"
      "  return textureSample(scene, scene_sampler, uv) * uniforms.gain\n"
      "    + textureSample(mask, mask_sampler, uv) * uniforms.weights.x;\n"
      "}\n", custom_bindings));
  CHECK(!flight_register_wgpu_custom_shader_source(
      state, "flight.ffi.wgpu-effect", "broken", custom_bindings));
  flight_free_wgpu_custom_shader_effect_bindings(custom_bindings);
  CHECK(!flight_is_wgpu_effect_resolvable(state, custom_shader_effect));
  void *custom_mask = flight_create_bitmap(1u, 1u, 0xffffffff);
  CHECK(custom_mask != NULL);
  flight_set_custom_shader_effect_bitmap_input(custom_shader, "mask", custom_mask);
  flight_free_bitmap_ref(custom_mask);
  flight_set_custom_shader_effect_uniform_number(custom_shader, "gain", 0.5f);
  float custom_weights[] = {0.25f, 0.75f};
  flight_set_custom_shader_effect_uniform_numbers(custom_shader, "weights", custom_weights, 2);
  CHECK(flight_is_wgpu_effect_resolvable(state, custom_shader_effect));
  const void *custom_effects[] = {custom_shader_effect};
  flight_begin_wgpu_frame(state);
  CHECK(flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_dest, effect_scratch, custom_effects, 1));
  CHECK(flight_set_custom_shader_effect_input_sampling(custom_shader, "mask", "nearest",
                                                         "mirror-repeat"));
  CHECK(flight_set_custom_shader_effect_blend(custom_shader, "add"));
  flight_set_effect_step_name(blur_effect, "early");
  const void *chain[] = {blur_effect, blur_effect, custom_shader_effect};
  flight_set_custom_shader_effect_chain_input(custom_shader, "mask", "");
  CHECK(flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_dest, effect_scratch, chain, 3));
  flight_set_custom_shader_effect_chain_input(custom_shader, "mask", "early");
  CHECK(flight_apply_wgpu_effects_to_render_texture(
      state, effect_texture_pool, effect_source, effect_dest, effect_scratch, chain, 3));
  flight_set_effect_step_name(blur_effect, "");
  flight_submit_wgpu_frame(state);


  /* The WGPU pool bracket transfers one owned list of shared Texture2D handles to C while it
   * retains every actual lease. The callback thread may use the lent state and pool normally;
   * nested brackets, teardown, free and submission stay refused, and every outstanding lease is
   * returned even when the callback reports false or leaks a pass. */
  void *lease_descriptor = flight_create_render_target_descriptor();
  void *lease_descriptors = flight_create_wgpu_render_texture_descriptor_list();
  void *lease_pool = flight_create_wgpu_render_texture_pool();
  CHECK(lease_descriptor != NULL && lease_descriptors != NULL && lease_pool != NULL);
  flight_set_render_target_descriptor_width(lease_descriptor, 6.0);
  flight_set_render_target_descriptor_height(lease_descriptor, 4.0);
  CHECK(flight_append_wgpu_render_texture_descriptor_list(lease_descriptors, lease_descriptor));
  CHECK(flight_append_wgpu_render_texture_descriptor_list(lease_descriptors, lease_descriptor));
  WgpuRenderTextureLeaseProbe lease_probe = {device, state, target, lease_pool, lease_descriptors,
                                              lease_descriptor, NULL, NULL, 0, false, false, false,
                                              false, false, false};
  CHECK(!flight_with_wgpu_render_textures(state, lease_pool, lease_descriptors,
                                           inspect_wgpu_render_texture_leases, &lease_probe));
  CHECK(lease_probe.calls == 1 && lease_probe.retained_texture != NULL);
  CHECK(lease_probe.cleared && lease_probe.nested_refused && lease_probe.teardown_refused &&
        lease_probe.item_dimensions_match);
  void *lease_explanation =
      flight_explain_wgpu_render_texture(state, lease_probe.retained_texture);
  CHECK(lease_explanation != NULL);
  CHECK(flight_get_wgpu_render_texture_explanation_status(lease_explanation) == 1);
  flight_free_wgpu_render_texture_explanation(lease_explanation);
  flight_free_texture2_d_ref(lease_probe.retained_texture);
  lease_probe.retained_texture = NULL;
  lease_probe.callback_result = true;
  CHECK(flight_with_wgpu_render_textures(state, lease_pool, lease_descriptors,
                                          inspect_wgpu_render_texture_leases, &lease_probe));
  CHECK(lease_probe.calls == 2 && lease_probe.retained_texture != NULL);
  flight_free_texture2_d_ref(lease_probe.retained_texture);
  lease_probe.retained_texture = NULL;
  lease_probe.leak_pass = true;
  CHECK(!flight_with_wgpu_render_textures(state, lease_pool, lease_descriptors,
                                           inspect_wgpu_render_texture_leases, &lease_probe));
  CHECK(lease_probe.calls == 3 && lease_probe.leaked_pass != NULL);
  CHECK(!flight_end_wgpu_render_pass(lease_probe.leaked_pass));
  flight_free_wgpu_render_pass_handle(lease_probe.leaked_pass);
  flight_free_texture2_d_ref(lease_probe.retained_texture);
  CHECK(!flight_with_wgpu_render_textures(state, lease_pool, lease_descriptors, NULL,
                                           &lease_probe));
  CHECK(lease_probe.calls == 3);
  flight_destroy_wgpu_render_texture_pool(state, lease_pool);
  flight_free_wgpu_render_texture_pool(lease_pool);
  flight_free_wgpu_render_texture_descriptor_list(lease_descriptors);
  flight_free_render_target_descriptor(lease_descriptor);

  /* Native WGPU values cross as device-bound registry tokens, never as wgpu layouts. The target
   * constructor lowers TextureFormat and optional values explicitly. External/effect consumers
   * clone the token's texture only after matching its originating device. */
  void *native_texture = flight_create_wgpu_texture_handle(state, 4, 4, -1);
  void *texture_target =
      flight_create_wgpu_texture_render_target(state, 4.0, 4.0, -1, -1, -1);
  void *external_options = flight_create_create_external_texture_options();
  CHECK(native_texture != NULL && texture_target != NULL && external_options != NULL);
  flight_set_create_external_texture_options_width(external_options, 4);
  flight_set_create_external_texture_options_height(external_options, 4);
  CHECK(flight_create_external_wgpu_texture(state, texture_target, external_options) == NULL);
  void *external_texture2d =
      flight_create_external_wgpu_texture(state, native_texture, external_options);
  CHECK(external_texture2d != NULL);
  void *external_texture = flight_texture2_d_ref_into_texture_ref(external_texture2d);
  CHECK(external_texture != NULL);
  CHECK(flight_dispose_external_wgpu_texture__texture(state, external_texture));
  flight_free_texture_ref(external_texture);
  flight_free_create_external_texture_options(external_options);

  void *effect_state = flight_create_wgpu_effect_state(state, NULL);
  CHECK(effect_state != NULL);
  CHECK(flight_set_wgpu_effect_velocity_texture(state, effect_state, native_texture));
  CHECK(flight_set_wgpu_effect_velocity_texture(state, effect_state, NULL));
  void *stale_native_texture = native_texture;
  flight_free_wgpu_texture_handle(native_texture);
  flight_free_wgpu_texture_handle(native_texture);
  CHECK(flight_create_external_wgpu_texture(state, stale_native_texture, NULL) == NULL);
  CHECK(!flight_set_wgpu_effect_velocity_texture(state, effect_state, stale_native_texture));
  flight_destroy_wgpu_texture_render_target(texture_target);
  flight_free_wgpu_texture_render_target(texture_target);

  /* The render-cache state is one plain carrier the caller owns: built over the owner's device
   * tier, refused for a NULL owner, independent of the device state it was built from, and never
   * closed by the owner's teardown, so the caller destroys and frees it after the owner below. */
  void *device_state = flight_create_wgpu_device_state(device);
  CHECK(device_state != NULL);
  CHECK(flight_create_wgpu_cache_state(NULL, device_state, NULL) == NULL);
  void *cache_state = flight_create_wgpu_cache_state(state, device_state, NULL);
  flight_free_wgpu_device_state(device_state);
  CHECK(cache_state != NULL && cache_state != state);
  flight_enable_wgpu_render_cache(state);
  flight_register_wgpu_scene2d_render_preset(cache_state);
  void *cache_proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(cache_proxies != NULL);
  WgpuFrameBorrowProbe frame_borrow = {state, cache_state, target, NULL, 0, true};
  CHECK(!flight_with_wgpu_frame_borrow(state, cache_state, use_borrowed_wgpu_frame,
                                        &frame_borrow));
  CHECK(frame_borrow.calls == 1 && frame_borrow.leaked_pass != NULL);
  CHECK(!flight_end_wgpu_render_pass(frame_borrow.leaked_pass));
  flight_free_wgpu_render_pass_handle(frame_borrow.leaked_pass);
  frame_borrow.leak_pass = false;
  CHECK(flight_with_wgpu_frame_borrow(state, cache_state, use_borrowed_wgpu_frame,
                                       &frame_borrow));
  CHECK(frame_borrow.calls == 2);
  CHECK(!flight_with_wgpu_frame_borrow(state, cache_state, NULL, &frame_borrow));
  CHECK(frame_borrow.calls == 2);

  FlightNode *root = flight_create_display_object();
  FlightNode *shapes = flight_create_scene2d_from_svg_document(svg, NULL, NULL);
  free(svg);
  CHECK(root != NULL && shapes != NULL);
  CHECK(flight_set_node2d_x(shapes, SCENE_OFFSET_X));
  CHECK(flight_set_node2d_y(shapes, SCENE_OFFSET_Y));
  FlightNode *added = flight_add_node_child(root, shapes);
  flight_free_node(added);
  /* Bake the subtree into a real cache, then attach the backend's native cache adapter to the
   * visible state. The caller-owned adapter ref can be released immediately: use_render_cache
   * also retains the same adapter in state, and the exact rendered-pixel comparison proves that
   * retained adapter still replaces the source subtree with the baked cache at prepare time. */
  void *owned_cache = flight_create_render_cache();
  CHECK(owned_cache != NULL);
  void *render_cache = flight_create_shared_render_cache(owned_cache);
  CHECK(render_cache != NULL);
  CHECK(flight_refresh_wgpu_render_cache(state, cache_state, cache_proxies, render_cache, root,
                                         NULL));
  /* Preserve the exact reference image through an explicit original-source pass. */
  void *plain_cache = render_cache;
  flight_set_custom_shader_effect_chain_input(custom_shader, "mask", "");
  flight_set_custom_shader_effect_uniform_number(custom_shader, "gain", 0.0f);
  custom_weights[0] = 1.0f;
  flight_set_custom_shader_effect_uniform_numbers(custom_shader, "weights", custom_weights, 2);
  CHECK(flight_set_custom_shader_effect_blend(custom_shader, "replace"));
  void *baked = flight_bake_wgpu_effect_cache(state, cache_state, cache_proxies,
                                               effect_texture_pool, root, custom_effects, 1, NULL);
  CHECK(baked != NULL);
  render_cache = flight_create_shared_render_cache(baked);
  CHECK(render_cache != NULL);
  flight_free_effect_ref(custom_shader_effect);
  flight_free_custom_shader_effect_ref(custom_shader);
  void *cache_adapter = flight_use_wgpu_render_cache(state, root, render_cache);
  CHECK(cache_adapter != NULL);
  flight_free_wgpu_render_state_render_proxy_adapter_ref(cache_adapter);
  flight_free_node(shapes);

  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(proxies != NULL);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  void *effect_output = flight_create_wgpu_texture_render_target(state, 4.0, 4.0, -1, -1, -1);
  CHECK(effect_output != NULL);
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  FlightWgpuRenderPassHandle *effect_pass =
      flight_begin_wgpu_effect_pass(pass, effect_state, NULL, -1);
  CHECK(effect_pass != NULL);
  CHECK(!flight_render_wgpu_scene2d(pass, proxies, root, NULL));
  CHECK(!flight_end_wgpu_render_pass(effect_pass));
  CHECK(flight_render_wgpu_scene2d(effect_pass, proxies, root, NULL));
  CHECK(flight_end_wgpu_effect_pass(effect_pass, effect_state, NULL, NULL, 0));
  flight_free_wgpu_render_pass_handle(effect_pass);
  effect_pass = flight_begin_wgpu_effect_pass(pass, effect_state, NULL, -1);
  CHECK(effect_pass != NULL);
  CHECK(!flight_end_wgpu_effect_pass_to_target(effect_pass, effect_state, NULL, NULL, 0, NULL));
  CHECK(flight_end_wgpu_effect_pass_to_target(effect_pass, effect_state, NULL, NULL, 0, effect_output));
  flight_free_wgpu_render_pass_handle(effect_pass);

  CHECK(flight_end_wgpu_render_pass(pass));
  flight_free_wgpu_render_pass_handle(pass);
  flight_destroy_wgpu_effect_state(state, effect_state);
  flight_free_wgpu_effect_state(effect_state);
  flight_submit_wgpu_frame(state);
  flight_destroy_wgpu_texture_render_target(effect_output);
  flight_free_wgpu_texture_render_target(effect_output);
  flight_invalidate_wgpu_effect_cache(state, root, plain_cache);
  flight_free_render_cache_ref(plain_cache);
  flight_invalidate_wgpu_effect_cache(state, root, render_cache);
  flight_destroy_wgpu_render_texture_pool(state, effect_texture_pool);
  flight_free_wgpu_render_texture_pool(effect_texture_pool);
  flight_free_effect_ref(bitmap_displacement_effect);
  flight_free_bitmap_displacement_effect_ref(bitmap_displacement);
  flight_free_texture2_d_ref(effect_source);
  flight_free_texture2_d_ref(effect_dest);
  flight_free_texture2_d_ref(effect_scratch);
  flight_free_effect_ref(blur_effect);
  flight_free_blur_effect_ref(blur);

  void *bitmap = flight_create_bitmap_from_headless_screen_render_target(target, 10000);
  CHECK(bitmap != NULL);
  FILE *out = fopen(argv[2], "wb");
  CHECK(out != NULL);
  for (uint32_t y = 0; y < SCENE_HEIGHT; ++y) {
    for (uint32_t x = 0; x < SCENE_WIDTH; ++x) {
      uint32_t pixel = flight_get_bitmap_pixel(bitmap, x, y);
      unsigned char bytes[4] = {(unsigned char)(pixel >> 24), (unsigned char)(pixel >> 16),
                                (unsigned char)(pixel >> 8), (unsigned char)pixel};
      CHECK(fwrite(bytes, 1, 4, out) == 4);
    }
  }
  CHECK(fclose(out) == 0);
  flight_free_bitmap_ref(bitmap);
  CHECK(verify_wgpu_custom_renderer(state, target) == 0);
  CHECK(verify_wgpu_explicit_custom_draw(state, target) == 0);
  CHECK(verify_wgpu_vendor_blend_mode(state, target) == 0);
  CHECK(verify_wgpu_texture_descriptors(state) == 0);
  CHECK(verify_wgpu_custom_draw_resources(state, target) == 0);

  /* Destroy the host while the render state still holds its device: the lent target is freed
   * with the host and refused afterwards, and the state stays a valid value to release. */
  flight_destroy_headless_host(host);
  CHECK(flight_create_bitmap_from_headless_screen_render_target(target, 1000) == NULL);
  flight_destroy_headless_host(host);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_destroy_wgpu_render_state(cache_state, cache_proxies);
  flight_free_wgpu_scene_2d_render_proxies(cache_proxies);
  flight_free_wgpu_render_state(cache_state);
  flight_free_render_cache_ref(render_cache);
  flight_free_node(root);
#ifdef FLIGHT_FFI_DELIBERATE_LEAK
  CHECK(flight_create_display_object() != NULL);
#endif
  printf("flight-ffi headless render: ok\n");
  return 0;
}
