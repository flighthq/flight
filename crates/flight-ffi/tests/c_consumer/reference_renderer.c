/* The C ABI instance of the shared 480x320 renderer reference. The same source is compiled once
 * for the real winit/wgpu presentation path and once for the SDL/GL path. Each path renders the
 * orange pre-interaction frame, drives one host pointer down/up at the authored control, renders
 * the activated green frame, captures real pixels and applies the shared feature oracle. */

#define _POSIX_C_SOURCE 200809L

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#if !defined(FLIGHT_HOST_WINIT) && !defined(FLIGHT_HOST_SDL)
#error "reference_renderer.c requires FLIGHT_HOST_WINIT or FLIGHT_HOST_SDL"
#endif

#define WIDTH 480u
#define HEIGHT 320u
#define FRAME_BYTES ((size_t)WIDTH * HEIGHT * 4u)
#define TITLE "Flight C ABI reference"

#define BACKGROUND 0x101827ffu
#define FILLED_RECTANGLE 0x2878e8ffu
#define FILLED_TRIANGLE 0x18c9c3ffu
#define STROKED_RECTANGLE 0xe23aa8ffu
#define SPRITE_RED 0xf24848ffu
#define SPRITE_YELLOW 0xf6cf3affu
#define SPRITE_GREEN 0x45d36bffu
#define SPRITE_PURPLE 0x8c62eaffu
#define TEXT_COLOR 0xffc94affu
#define INTERACTION_INITIAL 0xed7b2fffu
#define INTERACTION_ACTIVE 0x25b86affu
#define INTERACTION_STROKE 0xffffffffu
#define POINTER_MARKER 0x42e8ffffu

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* Shapes and text use the same coordinates and packed colours as REFERENCE_RENDERER_SCENE. The
 * quadrant image is authored below as a Bitmap and reaches the renderer only through a real
 * TextureSourceRef, Texture and SpriteData.texture ownership chain. */
static const char SCENE_SVG[] =
    "<svg xmlns='http://www.w3.org/2000/svg' width='480' height='320'>"
    "<rect x='0' y='0' width='480' height='320' fill='#101827'/>"
    "<rect x='24' y='24' width='124' height='72' fill='#2878e8'/>"
    "<path d='M170 190 L222 112 L282 190 Z' fill='#18c9c3'/>"
    "<rect x='24' y='118' width='124' height='72' fill='none' stroke='#e23aa8' "
    "stroke-width='10'/>"
    "<path fill='#ffc94a' d='"
    "M24 218h3v3h-3z M28 218h3v3h-3z M32 218h3v3h-3z M36 218h3v3h-3z "
    "M40 218h3v3h-3z M24 222h3v3h-3z M24 226h3v3h-3z M24 230h3v3h-3z "
    "M28 230h3v3h-3z M32 230h3v3h-3z M36 230h3v3h-3z M24 234h3v3h-3z "
    "M24 238h3v3h-3z M24 242h3v3h-3z M48 218h3v3h-3z M48 222h3v3h-3z "
    "M48 226h3v3h-3z M48 230h3v3h-3z M48 234h3v3h-3z M48 238h3v3h-3z "
    "M48 242h3v3h-3z M52 242h3v3h-3z M56 242h3v3h-3z M60 242h3v3h-3z "
    "M64 242h3v3h-3z M72 218h3v3h-3z M76 218h3v3h-3z M80 218h3v3h-3z "
    "M84 218h3v3h-3z M88 218h3v3h-3z M80 222h3v3h-3z M80 226h3v3h-3z "
    "M80 230h3v3h-3z M80 234h3v3h-3z M80 238h3v3h-3z M72 242h3v3h-3z "
    "M76 242h3v3h-3z M80 242h3v3h-3z M84 242h3v3h-3z M88 242h3v3h-3z "
    "M100 218h3v3h-3z M104 218h3v3h-3z M108 218h3v3h-3z M96 222h3v3h-3z "
    "M112 222h3v3h-3z M96 226h3v3h-3z M96 230h3v3h-3z M104 230h3v3h-3z "
    "M108 230h3v3h-3z M112 230h3v3h-3z M96 234h3v3h-3z M112 234h3v3h-3z "
    "M96 238h3v3h-3z M112 238h3v3h-3z M100 242h3v3h-3z M104 242h3v3h-3z "
    "M108 242h3v3h-3z M120 218h3v3h-3z M136 218h3v3h-3z M120 222h3v3h-3z "
    "M136 222h3v3h-3z M120 226h3v3h-3z M136 226h3v3h-3z M120 230h3v3h-3z "
    "M124 230h3v3h-3z M128 230h3v3h-3z M132 230h3v3h-3z M136 230h3v3h-3z "
    "M120 234h3v3h-3z M136 234h3v3h-3z M120 238h3v3h-3z M136 238h3v3h-3z "
    "M120 242h3v3h-3z M136 242h3v3h-3z M144 218h3v3h-3z M148 218h3v3h-3z "
    "M152 218h3v3h-3z M156 218h3v3h-3z M160 218h3v3h-3z M152 222h3v3h-3z "
    "M152 226h3v3h-3z M152 230h3v3h-3z M152 234h3v3h-3z M152 238h3v3h-3z "
    "M152 242h3v3h-3z M192 218h3v3h-3z M196 218h3v3h-3z M200 218h3v3h-3z "
    "M204 218h3v3h-3z M208 218h3v3h-3z M200 222h3v3h-3z M200 226h3v3h-3z "
    "M200 230h3v3h-3z M200 234h3v3h-3z M200 238h3v3h-3z M200 242h3v3h-3z "
    "M220 218h3v3h-3z M224 218h3v3h-3z M228 218h3v3h-3z M232 218h3v3h-3z "
    "M216 222h3v3h-3z M216 226h3v3h-3z M220 230h3v3h-3z M224 230h3v3h-3z "
    "M228 230h3v3h-3z M232 234h3v3h-3z M232 238h3v3h-3z M216 242h3v3h-3z "
    "M220 242h3v3h-3z M224 242h3v3h-3z M228 242h3v3h-3z'/>"
    "<g id='initial-control'>"
    "<rect x='310' y='208' width='142' height='80' fill='#ed7b2f' stroke='#ffffff' "
    "stroke-width='4'/>"
    "</g>"
    "<g id='active-control'>"
    "<rect x='310' y='208' width='142' height='80' fill='#25b86a' stroke='#ffffff' "
    "stroke-width='4'/>"
    "<rect x='410' y='242' width='12' height='12' fill='#42e8ff'/>"
    "</g>"
    "</svg>";

typedef struct InteractionObservation {
  FlightNode *initial;
  FlightNode *active;
  unsigned pointer_down;
  unsigned pointer_up;
  unsigned activated;
} InteractionObservation;

static bool inside_control(void *event) {
  double x = flight_get_input_pointer_data_x(event);
  double y = flight_get_input_pointer_data_y(event);
  return x >= 310.0 && x < 452.0 && y >= 208.0 && y < 288.0;
}

static void pointer_down(void *opaque, void *event) {
  InteractionObservation *observation = opaque;
  if (inside_control(event)) {
    observation->pointer_down += 1u;
  }
}

static void pointer_up(void *opaque, void *event) {
  InteractionObservation *observation = opaque;
  if (inside_control(event)) {
    observation->pointer_up += 1u;
    if (observation->pointer_down == 1u && observation->activated == 0u) {
      (void)flight_set_node_enabled(observation->initial, false);
      (void)flight_set_node_enabled(observation->active, true);
      observation->activated = 1u;
    }
  }
}

static bool near_channel(unsigned char actual, unsigned char expected, unsigned char tolerance) {
  int difference = (int)actual - (int)expected;
  return difference >= -(int)tolerance && difference <= (int)tolerance;
}

static bool pixel_matches(const unsigned char *frame, unsigned x, unsigned y, uint32_t rgba,
                          unsigned char tolerance) {
  const unsigned char *pixel = frame + ((size_t)y * WIDTH + x) * 4u;
  return near_channel(pixel[0], (unsigned char)(rgba >> 24), tolerance) &&
         near_channel(pixel[1], (unsigned char)(rgba >> 16), tolerance) &&
         near_channel(pixel[2], (unsigned char)(rgba >> 8), tolerance) &&
         near_channel(pixel[3], (unsigned char)rgba, tolerance);
}

static size_t count_color(const unsigned char *frame, unsigned x, unsigned y, unsigned width,
                          unsigned height, uint32_t rgba, unsigned char tolerance) {
  size_t count = 0;
  for (unsigned row = y; row < y + height; ++row) {
    for (unsigned column = x; column < x + width; ++column) {
      if (pixel_matches(frame, column, row, rgba, tolerance)) {
        count += 1u;
      }
    }
  }
  return count;
}

static bool frame_matches_oracle(const unsigned char *initial, const unsigned char *final_frame) {
  static const struct {
    unsigned x;
    unsigned y;
    uint32_t color;
    unsigned char tolerance;
  } probes[] = {
      {470u, 310u, BACKGROUND, 8u},
      {40u, 40u, FILLED_RECTANGLE, 8u},
      {222u, 160u, FILLED_TRIANGLE, 10u},
      {170u, 189u, FILLED_TRIANGLE, 10u},
      {24u, 150u, STROKED_RECTANGLE, 12u},
      {86u, 154u, BACKGROUND, 8u},
      {218u, 40u, SPRITE_RED, 4u},
      {250u, 40u, SPRITE_YELLOW, 4u},
      {218u, 72u, SPRITE_GREEN, 4u},
      {250u, 72u, SPRITE_PURPLE, 4u},
      {202u, 24u, SPRITE_RED, 4u},
      {265u, 24u, SPRITE_YELLOW, 4u},
      {202u, 87u, SPRITE_GREEN, 4u},
      {265u, 87u, SPRITE_PURPLE, 4u},
      {310u, 248u, INTERACTION_STROKE, 12u},
      {380u, 240u, INTERACTION_ACTIVE, 12u},
      {416u, 248u, POINTER_MARKER, 10u},
  };
  if (!pixel_matches(initial, 380u, 240u, INTERACTION_INITIAL, 12u) ||
      !pixel_matches(initial, 416u, 248u, INTERACTION_INITIAL, 12u)) {
    return false;
  }
  for (size_t index = 0; index < sizeof probes / sizeof probes[0]; ++index) {
    if (!pixel_matches(final_frame, probes[index].x, probes[index].y, probes[index].color,
                       probes[index].tolerance)) {
      return false;
    }
  }
  return count_color(final_frame, 24u, 218u, 252u, 70u, TEXT_COLOR, 16u) >= 300u;
}

static bool write_frame(const char *path, const unsigned char *frame) {
  if (path == NULL) {
    return true;
  }
  FILE *file = fopen(path, "wb");
  if (file == NULL) {
    return false;
  }
  bool ok = fwrite(frame, 1, FRAME_BYTES, file) == FRAME_BYTES;
  return fclose(file) == 0 && ok;
}

static bool assign_sprite_texture(FlightNode *sprite) {
  void *bitmap = flight_create_bitmap(64u, 64u, -1);
  if (bitmap == NULL) {
    return false;
  }
  for (unsigned y = 0; y < 64u; ++y) {
    for (unsigned x = 0; x < 64u; ++x) {
      uint32_t color;
      if (y < 32u) {
        color = x < 32u ? SPRITE_RED : SPRITE_YELLOW;
      } else {
        color = x < 32u ? SPRITE_GREEN : SPRITE_PURPLE;
      }
      flight_set_bitmap_pixel(bitmap, x, y, color);
    }
  }

  void *source = flight_bitmap_as_texture_source(bitmap);
  void *texture = flight_create_texture(NULL);
  bool ok = source != NULL && texture != NULL;
  if (ok) {
    flight_set_texture_source__texture(texture, source);
    ok = flight_set_sprite_texture(sprite, texture);
  }

  flight_free_texture_ref(texture);
  flight_free_texture_source_ref(source);
  flight_free_bitmap_ref(bitmap);
  if (ok) {
    void *retained = flight_get_sprite_texture(sprite);
    ok = retained != NULL;
    flight_free_texture_ref(retained);
  }
  return ok;
}

typedef struct ReferenceScene {
  FlightNode *root;
  FlightNode *initial;
  FlightNode *active;
  FlightNode *sprite;
} ReferenceScene;

static void free_reference_scene(ReferenceScene *scene) {
  if (scene->sprite != NULL) {
    flight_free_node(scene->sprite);
  }
  if (scene->active != NULL) {
    flight_free_node(scene->active);
  }
  if (scene->initial != NULL) {
    flight_free_node(scene->initial);
  }
  if (scene->root != NULL) {
    flight_free_node(scene->root);
  }
  memset(scene, 0, sizeof *scene);
}

static bool create_reference_scene(ReferenceScene *scene) {
  memset(scene, 0, sizeof *scene);
  scene->root = flight_create_scene2d_from_svg_document(SCENE_SVG, NULL, NULL);
  if (scene->root == NULL || flight_get_node_child_count(scene->root) != 7u) {
    free_reference_scene(scene);
    return false;
  }
  scene->initial = flight_get_node_child_at(scene->root, 5u);
  scene->active = flight_get_node_child_at(scene->root, 6u);
  scene->sprite = flight_create_sprite();
  if (scene->initial == NULL || scene->active == NULL || scene->sprite == NULL ||
      !flight_set_node_enabled(scene->active, false) ||
      !flight_set_node2d_x(scene->sprite, 202.0) ||
      !flight_set_node2d_y(scene->sprite, 24.0) || !assign_sprite_texture(scene->sprite)) {
    free_reference_scene(scene);
    return false;
  }
  FlightNode *added = flight_add_node_child(scene->root, scene->sprite);
  if (added == NULL) {
    free_reference_scene(scene);
    return false;
  }
  flight_free_node(added);
  if (flight_get_node_child_count(scene->root) != 8u) {
    free_reference_scene(scene);
    return false;
  }
  return true;
}

#if defined(FLIGHT_HOST_WINIT)

static bool capture_winit_frame(unsigned char *frame) {
  FILE *pixels = popen(
      "window=$(xdotool search --onlyvisible --name '^" TITLE "$' | head -1) && "
      "[ -n \"$window\" ] && xwd -silent -id \"$window\" | "
      "convert xwd:- -crop 480x320+0+0 -depth 8 rgba:-",
      "r");
  if (pixels == NULL) {
    return false;
  }
  size_t size = fread(frame, 1, FRAME_BYTES, pixels);
  int status = pclose(pixels);
  return status == 0 && size == FRAME_BYTES;
}

static bool render_winit_frame(FlightWinitHost *host, void *state, void *target, void *proxies,
                               const FlightNode *root) {
  if (flight_pump_winit_host(host, NULL) != 0u ||
      !flight_prepare_wgpu_scene_2d_render(state, proxies, root)) {
    return false;
  }
  FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
  if (pass == NULL) {
    return false;
  }
  bool ok = flight_render_wgpu_scene2d(pass, proxies, root, NULL) &&
            flight_end_wgpu_render_pass(pass);
  flight_free_wgpu_render_pass_handle(pass);
  flight_submit_wgpu_frame(state);
  return ok;
}

static int run_winit(const char *initial_path, const char *final_path) {
  const struct timespec delay = {0, 20000000};
  CHECK(getenv("FLIGHT_FFI_PRIVATE_X11") != NULL);
  FlightWinitHost *host = flight_create_winit_host(TITLE, WIDTH, HEIGHT, true, 0u);
  CHECK(host != NULL);
  void *device = flight_get_winit_host_wgpu_device(host);
  void *target = flight_create_winit_host_render_target(host);
  void *app_capability = flight_get_winit_host_app_loop_capability(host);
  void *lifecycle = flight_get_winit_host_lifecycle_capability(host);
  void *ingress = flight_get_winit_host_input_ingress_capability(host);
  void *source = flight_get_winit_host_input_source(host);
  CHECK(device && target && app_capability && lifecycle && ingress && source);

  void *state = flight_create_wgpu_render_state(device, NULL);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  ReferenceScene scene;
  CHECK(state && proxies && create_reference_scene(&scene));

  flight_register_wgpu_standard_material(state);
  flight_register_standard_wgpu_texture_resolvers(state);
  flight_register_wgpu_scene2d_render_preset(state);
  flight_enable_wgpu_stroke_path_tessellation(state);

  void *app = flight_create_app_loop();
  void *input = flight_create_input_manager();
  InteractionObservation observation = {scene.initial, scene.active, 0u, 0u, 0u};
  void *down_connection =
      flight_connect_input_manager_on_pointer_down(input, pointer_down, &observation, NULL, 0, false, NULL);
  void *up_connection =
      flight_connect_input_manager_on_pointer_up(input, pointer_up, &observation, NULL, 0, false, NULL);
  CHECK(app && input && down_connection && up_connection);
  flight_attach_pointer_input(ingress, input, source, NULL);
  flight_start_app_loop(app_capability, lifecycle, app, NULL);

  unsigned char *initial_frame = malloc(FRAME_BYTES);
  unsigned char *final_frame = malloc(FRAME_BYTES);
  unsigned char *repeat_frame = malloc(FRAME_BYTES);
  CHECK(initial_frame && final_frame && repeat_frame);
  CHECK(render_winit_frame(host, state, target, proxies, scene.root));
  thrd_sleep(&delay, NULL);
  CHECK(capture_winit_frame(initial_frame));

  CHECK(system("xdotool search --onlyvisible --name '^" TITLE
               "$' mousemove --window %1 416 248 mousedown 1 mouseup 1") == 0);
  for (unsigned attempt = 0; attempt < 20u && observation.activated == 0u; ++attempt) {
    CHECK(flight_pump_winit_host(host, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
  CHECK(observation.pointer_down == 1u && observation.pointer_up == 1u &&
        observation.activated == 1u);

  CHECK(render_winit_frame(host, state, target, proxies, scene.root));
  thrd_sleep(&delay, NULL);
  CHECK(capture_winit_frame(final_frame));
  CHECK(render_winit_frame(host, state, target, proxies, scene.root));
  thrd_sleep(&delay, NULL);
  CHECK(capture_winit_frame(repeat_frame));
  CHECK(memcmp(final_frame, repeat_frame, FRAME_BYTES) == 0);
  CHECK(frame_matches_oracle(initial_frame, final_frame));
  CHECK(write_frame(initial_path, initial_frame));
  CHECK(write_frame(final_path, final_frame));

  free(repeat_frame);
  free(final_frame);
  free(initial_frame);
  flight_stop_app_loop(app);
  flight_detach_pointer_input(input, source);
  flight_free_signal_connection(up_connection);
  flight_free_signal_connection(down_connection);
  flight_free_input_manager_ref(input);
  flight_free_app_loop_ref(app);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  free_reference_scene(&scene);
  CHECK(flight_destroy_winit_host(host));
  puts("flight-ffi C reference wgpu: ok");
  return 0;
}

#endif

#if defined(FLIGHT_HOST_SDL)

static void flip_sdl_frame(unsigned char *frame) {
  unsigned char row[WIDTH * 4u];
  for (unsigned y = 0; y < HEIGHT / 2u; ++y) {
    unsigned char *top = frame + (size_t)y * WIDTH * 4u;
    unsigned char *bottom = frame + (size_t)(HEIGHT - 1u - y) * WIDTH * 4u;
    memcpy(row, top, sizeof row);
    memcpy(top, bottom, sizeof row);
    memcpy(bottom, row, sizeof row);
  }
}

static bool render_sdl_frame(FlightSdlGlHost *host, void *state, void *target, void *proxies,
                             const FlightNode *root, unsigned char *frame) {
  if (!flight_prepare_gl_scene_2d_render(state, proxies, root)) {
    return false;
  }
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  if (pass == NULL) {
    return false;
  }
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  bool ok = flight_end_gl_render_pass(state, pass);
  flight_free_gl_render_pass(pass);
  if (!ok || !flight_read_sdl_host_gl_pixels(host, 0, 0, (int)WIDTH, (int)HEIGHT, frame,
                                             FRAME_BYTES)) {
    return false;
  }
  flip_sdl_frame(frame);
  return true;
}

static int run_sdl(const char *initial_path, const char *final_path) {
  const struct timespec delay = {0, 20000000};
  CHECK(getenv("FLIGHT_FFI_PRIVATE_X11") != NULL);
  void *options = flight_create_sdl_host_options(TITLE, WIDTH, HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  CHECK(host != NULL);
  CHECK(flight_make_sdl_host_gl_context_current(host));

  void *state_options = flight_gl_scene2d_render_preset();
  CHECK(state_options != NULL);
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  void *target = flight_create_gl_screen_render_target(host, WIDTH, HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  ReferenceScene scene;
  CHECK(state && target && proxies && create_reference_scene(&scene));

  void *input = flight_create_input_manager();
  InteractionObservation observation = {scene.initial, scene.active, 0u, 0u, 0u};
  void *down_connection = flight_connect_input_manager_on_pointer_down(
      input, pointer_down, &observation, NULL, 0, false, NULL);
  void *up_connection = flight_connect_input_manager_on_pointer_up(
      input, pointer_up, &observation, NULL, 0, false, NULL);
  CHECK(input && down_connection && up_connection);
  CHECK(flight_attach_sdl_host_pointer_input(host, input));

  unsigned char *initial_frame = malloc(FRAME_BYTES);
  unsigned char *final_frame = malloc(FRAME_BYTES);
  unsigned char *repeat_frame = malloc(FRAME_BYTES);
  CHECK(initial_frame && final_frame && repeat_frame);
  CHECK(render_sdl_frame(host, state, target, proxies, scene.root, initial_frame));
  CHECK(flight_present_sdl_host_gl(host));
  thrd_sleep(&delay, NULL);

  CHECK(system("xdotool search --onlyvisible --name '^" TITLE
               "$' mousemove --window %1 416 248 mousedown 1 mouseup 1") == 0);
  for (unsigned attempt = 0; attempt < 20u && observation.activated == 0u; ++attempt) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    thrd_sleep(&delay, NULL);
  }
  CHECK(observation.pointer_down == 1u && observation.pointer_up == 1u &&
        observation.activated == 1u);

  CHECK(render_sdl_frame(host, state, target, proxies, scene.root, final_frame));
  CHECK(flight_present_sdl_host_gl(host));
  CHECK(render_sdl_frame(host, state, target, proxies, scene.root, repeat_frame));
  CHECK(memcmp(final_frame, repeat_frame, FRAME_BYTES) == 0);
  CHECK(frame_matches_oracle(initial_frame, final_frame));
  CHECK(write_frame(initial_path, initial_frame));
  CHECK(write_frame(final_path, final_frame));

  free(repeat_frame);
  free(final_frame);
  free(initial_frame);
  CHECK(flight_detach_sdl_host_pointer_input(host, input));
  flight_free_signal_connection(up_connection);
  flight_free_signal_connection(down_connection);
  flight_free_input_manager_ref(input);
  flight_free_gl_screen_render_target(target);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_free_gl_render_state(state);
  free_reference_scene(&scene);
  flight_destroy_sdl_host(host);
  puts("flight-ffi C reference SDL GL: ok");
  return 0;
}

#endif

int main(int argc, char **argv) {
  CHECK(argc == 1 || argc == 3);
  const char *initial_path = argc == 3 ? argv[1] : NULL;
  const char *final_path = argc == 3 ? argv[2] : NULL;
#if defined(FLIGHT_HOST_WINIT)
  return run_winit(initial_path, final_path);
#else
  return run_sdl(initial_path, final_path);
#endif
}
