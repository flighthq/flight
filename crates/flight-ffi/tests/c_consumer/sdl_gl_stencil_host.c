/* Proves that the GL options a C caller sets on SDL host options reach the window it creates.
 *
 * A host created with flight_set_sdl_host_options_stencil(options, true) must give its default
 * framebuffer a stencil attachment, so a circular vector clip realizes on screen. A host created
 * without it must report the missing attachment and suppress the clipped subtree instead. Only
 * one SDL host may be live, so the two hosts run one after the other.
 */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define SCENE_WIDTH 48
#define SCENE_HEIGHT 32
#define TOLERANCE 8

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* A white rectangle covering the whole window. */
static const char SCENE_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect x=\"0\" y=\"0\" width=\"48\" height=\"32\" fill=\"#ffffff\"/>"
    "</svg>";

static bool near_channel(unsigned char actual, unsigned char expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

/* The default framebuffer reads bottom-up, so row y of the window is row height - 1 - y. */
static bool pixel_matches(const unsigned char *frame, int x, int y, uint32_t rgba) {
  const unsigned char *pixel = frame + ((SCENE_HEIGHT - 1 - y) * SCENE_WIDTH + x) * 4;
  return near_channel(pixel[0], (unsigned char)(rgba >> 24)) &&
         near_channel(pixel[1], (unsigned char)(rgba >> 16)) &&
         near_channel(pixel[2], (unsigned char)(rgba >> 8)) &&
         near_channel(pixel[3], (unsigned char)rgba);
}

/* Renders the white scene through a circular clip centred in the window over a blue clear, then
 * reports whether the clip realized (white centre, blue corner) or suppressed the subtree (blue
 * centre). Returns 0 when the observed behaviour matches the requested stencil. */
static int render_clipped_scene(bool stencil, int *skipped) {
  void *options =
      flight_create_sdl_host_options("flight-ffi sdl gl stencil", SCENE_WIDTH, SCENE_HEIGHT, true);
  CHECK(options != NULL);
  CHECK(flight_set_sdl_host_options_stencil(options, stencil));
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi SDL GL stencil host: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    *skipped = 1;
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  void *state_options = flight_gl_render_infrastructure();
  CHECK(state_options != NULL);
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);
  flight_enable_gl_clip_support(state);

  FlightNode *root = flight_create_display_object();
  FlightNode *shapes = flight_create_scene2d_from_svg_document(SCENE_SVG, NULL, NULL);
  CHECK(root != NULL && shapes != NULL);
  FlightNode *rectangle = flight_get_node_child_at(shapes, 0);
  CHECK(rectangle != NULL);
  flight_free_node(flight_add_node_child(root, shapes));
  void *clip = flight_create_clip_region_from_circle(24.0, 16.0, 8.0, 0.1);
  CHECK(clip != NULL);
  CHECK(flight_set_node2d_clip(shapes, clip));
  flight_free_clip_region_ref(clip);

  const FlightBuiltinGlNodeRenderer *scene_renderer = flight_get_gl_scene2d_renderer();
  const FlightBuiltinGlNodeRenderer *shape_renderer = flight_get_gl_shape_renderer();
  CHECK(scene_renderer != NULL && shape_renderer != NULL);
  char *root_kind = flight_get_node_kind(root);
  char *container_kind = flight_get_node_kind(shapes);
  char *rectangle_kind = flight_get_node_kind(rectangle);
  CHECK(root_kind != NULL && container_kind != NULL && rectangle_kind != NULL);
  flight_register_gl_node_renderer(state, root_kind, scene_renderer);
  flight_register_gl_node_renderer(state, container_kind, scene_renderer);
  flight_register_gl_node_renderer(state, rectangle_kind, shape_renderer);
  flight_free_string(root_kind);
  flight_free_string(container_kind);
  flight_free_string(rectangle_kind);

  void *target = flight_create_gl_screen_render_target(host, SCENE_WIDTH, SCENE_HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *blue_clear = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  unsigned char *frame = malloc((size_t)SCENE_WIDTH * SCENE_HEIGHT * 4);
  CHECK(target != NULL && proxies != NULL && blue_clear != NULL && frame != NULL);
  CHECK(flight_clear_gl_render_target(target, blue_clear));
  flight_free_render_target_clear(blue_clear);
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));

  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  char *problem = flight_explain_gl_vector_clip(state);
  if (stencil) {
    if (problem != NULL) {
      fprintf(stderr, "stencil requested but the host reported: %s\n", problem);
    }
    CHECK(problem == NULL);
  } else {
    CHECK(problem != NULL &&
          strcmp(problem, "GL vector clipping requires a stencil attachment") == 0);
  }
  flight_free_string(problem);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                      (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 2, 2, UINT32_C(0x0000ffff)));
  CHECK(pixel_matches(frame, 45, 29, UINT32_C(0x0000ffff)));
  CHECK(pixel_matches(frame, 24, 16, stencil ? UINT32_C(0xffffffff) : UINT32_C(0x0000ffff)));
  free(frame);

  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_node(shapes);
  flight_free_node(root);
  flight_free_gl_render_state(state);
  flight_destroy_sdl_host(host);
  return 0;
}

int main(void) {
  /* WGPU options always carry their own depth-stencil attachment, so the GL-only setter refuses
   * them, and NULL options are refused. */
  CHECK(!flight_set_sdl_host_options_stencil(NULL, true));
  void *wgpu_options = flight_create_sdl_host_wgpu_options("", SCENE_WIDTH, SCENE_HEIGHT, false);
  CHECK(wgpu_options != NULL);
  CHECK(!flight_set_sdl_host_options_stencil(wgpu_options, true));
  flight_free_sdl_host_options(wgpu_options);

  int skipped = 0;
  CHECK(render_clipped_scene(true, &skipped) == 0);
  if (skipped) {
    return 0;
  }
  CHECK(render_clipped_scene(false, &skipped) == 0);
  printf("flight-ffi SDL GL stencil host: ok\n");
  return 0;
}
