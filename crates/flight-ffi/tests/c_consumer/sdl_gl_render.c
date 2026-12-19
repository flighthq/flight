/* Strict C windowed render on the SDL GL host: the host opens a window with a current GL context,
 * a render state is built over it with no node renderer bound, and renderers are then bound by
 * kind: the scene renderer to the display-object kind, the built-in shape renderer to the
 * imported background's shape kind and to a caller-chosen kind the two foreground rectangles
 * carry. The scene is an SVG-imported subtree under a display-object root, offset through the node
 * transform, rendered into the window's screen render target, read back from the default
 * framebuffer and presented.
 *
 * The first frame draws with the caller's kind unbound, so only the background shows; the second
 * binds it, so both rectangles draw. Prints a skip line when SDL cannot open a GL window. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define SCENE_WIDTH 48
#define SCENE_HEIGHT 32
#define SCENE_OFFSET_X 4.0
#define SCENE_OFFSET_Y 2.0
#define CUSTOM_KIND "flight.ffi.SdlGlRectangle"
#define FOREIGN_DRAW_KIND "flight.ffi.SdlGlCustomDraw"
#define TOLERANCE 8

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* A white background reaching past the window after the offset, a red and a green rectangle. */
static const char SCENE_SVG[] =
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"48\" height=\"32\">"
    "<rect x=\"-8\" y=\"-8\" width=\"64\" height=\"48\" fill=\"#ffffff\"/>"
    "<rect x=\"2\" y=\"2\" width=\"12\" height=\"10\" fill=\"#ff0000\"/>"
    "<rect x=\"20\" y=\"8\" width=\"16\" height=\"14\" fill=\"#00ff00\"/>"
    "</svg>";

typedef struct Probe {
  int x;
  int y;
  uint32_t first_frame;
  uint32_t second_frame;
} Probe;

#if defined(FLIGHT_HOST_IMAGE_WGPU)
typedef struct ShapeRasterizerProbe {
  size_t calls;
  size_t command_count;
  size_t releases;
  uint32_t color;
} ShapeRasterizerProbe;

static uint32_t output_gl_raster_shape(void *opaque, size_t command_count) {
  ShapeRasterizerProbe *probe = opaque;
  probe->calls++;
  probe->command_count = command_count;
  return probe->color;
}

static void release_gl_raster_shape(void *opaque) {
  ShapeRasterizerProbe *probe = opaque;
  probe->releases++;
}
#endif

typedef struct GlStateBracketProbe {
  FlightSdlGlHost *host;
  int calls;
  bool callback_result;
  bool registry_reentry_result;
} GlStateBracketProbe;

/* SDL's native loader returns a function pointer while its GL context is current. */
extern void (*SDL_GL_GetProcAddress(const char *name))(void);

typedef struct GlCustomRendererProbe {
  FlightSdlGlHost *host;
  int calls;
  int releases;
  bool draw_reentered;
  bool release_reentered;
  void (*enable)(unsigned int);
  void (*scissor)(int, int, int, int);
  void (*clear_color)(float, float, float, float);
  void (*clear)(unsigned int);
  void (*use_program)(unsigned int);
} GlCustomRendererProbe;

typedef struct GlRenderTextureCallbackProbe {
  void *state;
  void *proxies;
  const FlightNode *root;
  void *pass;
  int calls;
  bool state_only_refused;
  bool end_refused;
} GlRenderTextureCallbackProbe;

typedef struct GlRenderTextureLeaseProbe {
  FlightSdlGlHost *host;
  void *state;
  void *pool;
  void *descriptors;
  void *retained_texture;
  int calls;
  bool callback_result;
  bool state_refused;
  bool pool_refused;
  bool nested_refused;
  bool item_dimensions_match;
} GlRenderTextureLeaseProbe;

static bool visit_raw_gl_scope(void *opaque) {
  GlStateBracketProbe *probe = opaque;
  probe->calls += 1;
  probe->registry_reentry_result = flight_make_sdl_host_gl_context_current(probe->host);
  return probe->callback_result;
}

static void draw_custom_blue_rectangle(void *opaque) {
  GlCustomRendererProbe *probe = opaque;
  probe->calls++;
  probe->draw_reentered = flight_make_sdl_host_gl_context_current(probe->host);
  probe->enable(0x0c11u); /* GL_SCISSOR_TEST */
  probe->scissor(6, 10, 31, 18);
  probe->clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  probe->clear(0x00004000u); /* GL_COLOR_BUFFER_BIT */
  probe->use_program(0);
}

static void release_custom_gl_renderer(void *opaque) {
  GlCustomRendererProbe *probe = opaque;
  probe->releases++;
  probe->release_reentered = flight_make_sdl_host_gl_context_current(probe->host);
}

static void draw_into_gl_render_texture(void *opaque, void *pass) {
  GlRenderTextureCallbackProbe *probe = opaque;
  probe->calls += 1;
  probe->pass = pass;
  probe->state_only_refused = flight_get_gl_current_render_pass(probe->state) == NULL;
  probe->end_refused = !flight_end_gl_render_pass(probe->state, pass);
  flight_render_gl_scene2d(probe->state, probe->proxies, pass, probe->root, NULL);
}

static bool inspect_gl_render_texture_leases(void *opaque, void *lease_list) {
  GlRenderTextureLeaseProbe *probe = opaque;
  probe->calls += 1;
  bool valid = flight_get_gl_render_texture_lease_list_len(lease_list) == 2;
  void *first = flight_get_gl_render_texture_lease_list_item(lease_list, 0);
  void *second = flight_get_gl_render_texture_lease_list_item(lease_list, 1);
  valid = valid && first != NULL && second != NULL;
  probe->state_refused = first != NULL && !flight_clear_gl_render_texture(probe->state, first);
  probe->pool_refused = first != NULL &&
                        !flight_release_gl_render_texture(probe->state, probe->pool, first);
  probe->nested_refused = !flight_with_gl_render_textures(
      probe->state, probe->pool, probe->descriptors, inspect_gl_render_texture_leases, probe);
  flight_free_gl_render_texture_pool(probe->pool);
  flight_destroy_sdl_host(probe->host);
  if (first != NULL) {
    probe->retained_texture = first;
  }
  void *generic_texture = flight_texture2_d_ref_into_texture_ref(second);
  probe->item_dimensions_match = generic_texture != NULL &&
                                  flight_get_texture_width__texture(generic_texture) == 6 &&
                                  flight_get_texture_height__texture(generic_texture) == 4;
  flight_free_texture_ref(generic_texture);
  flight_free_gl_render_texture_lease_list(lease_list);
  return probe->callback_result && valid && probe->state_refused && probe->pool_refused &&
         probe->nested_refused && probe->item_dimensions_match;
}

/* Interior pixels of each rectangle after the offset, top-down, and a background corner. */
static const Probe PROBES[] = {
    {12, 9, 0xffffffffu, 0xff0000ffu},
    {32, 18, 0xffffffffu, 0x00ff00ffu},
    {1, 1, 0xffffffffu, 0xffffffffu},
};

static bool near_channel(unsigned char actual, unsigned char expected) {
  int difference = (int)actual - (int)expected;
  return difference >= -TOLERANCE && difference <= TOLERANCE;
}

/* The default framebuffer reads bottom-up, so row y of the window is row height - 1 - y. */
typedef struct {
  int lost;
  int restored;
} RenderContextEvents;

static void count_render_context_lost(void *opaque) {
  ((RenderContextEvents *)opaque)->lost++;
}

static void count_render_context_restored(void *opaque) {
  ((RenderContextEvents *)opaque)->restored++;
}

/* Replaces the GL context on the host's own window. The window hears the loss and then the
 * restoration, and a render state made afresh on the new context clears and reads back that same
 * window. Everything built on the old context was released before this runs. */
static int verify_gl_context_restore(FlightSdlGlHost *host, void *gl_capability, void *app_window,
                                     void *host_surface) {
  RenderContextEvents events = {0, 0};
  void *lost = flight_connect_app_window_on_render_context_lost(
      app_window, count_render_context_lost, &events, NULL, 0, false, NULL);
  void *restored = flight_connect_app_window_on_render_context_restored(
      app_window, count_render_context_restored, &events, NULL, 0, false, NULL);
  CHECK(lost != NULL && restored != NULL);
  flight_attach_window_render_context(gl_capability, app_window, host_surface);

  CHECK(flight_force_sdl_host_gl_context_loss(host));
  CHECK(flight_force_sdl_host_gl_context_loss(host));
  CHECK(events.lost == 1 && events.restored == 0);
  CHECK(!flight_is_sdl_host_gl_context_current(host));
  CHECK(flight_restore_sdl_host_gl_context(host));
  CHECK(events.lost == 1 && events.restored == 1);
  CHECK(flight_is_sdl_host_gl_context_current(host));

  void *options = flight_gl_render_infrastructure();
  CHECK(options != NULL);
  void *state = flight_create_gl_render_state(host, options);
  flight_free_gl_render_state_options(options);
  CHECK(state != NULL);
  void *target = flight_create_gl_screen_render_target(host, SCENE_WIDTH, SCENE_HEIGHT);
  CHECK(target != NULL);
  void *green = flight_create_render_target_clear_color(0.0f, 1.0f, 0.0f, 1.0f);
  CHECK(green != NULL);
  CHECK(flight_clear_gl_render_target(target, green));
  flight_free_render_target_clear(green);
  unsigned char pixel[4] = {0};
  CHECK(!flight_read_sdl_host_gl_pixels(host, 0, 0, 1, 1, pixel, sizeof pixel - 1));
  CHECK(!flight_read_sdl_host_gl_pixels(host, 0, 0, -1, 1, pixel, sizeof pixel));
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, 1, 1, pixel, sizeof pixel));
  CHECK(pixel[0] <= 2 && pixel[1] >= 253 && pixel[2] <= 2 && pixel[3] >= 253);
  CHECK(flight_present_sdl_host_gl(host));
  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);

  /* A replacement can be repeated, and each one is reported once. */
  CHECK(flight_restore_sdl_host_gl_context(host));
  CHECK(events.lost == 2 && events.restored == 2);
  CHECK(flight_make_sdl_host_gl_context_current(host));

  flight_detach_window_render_context(app_window);
  flight_disconnect_signal_connection(lost);
  flight_disconnect_signal_connection(restored);
  flight_free_signal_connection(lost);
  flight_free_signal_connection(restored);
  return 0;
}

static bool pixel_matches(const unsigned char *frame, int x, int y, uint32_t rgba) {
  const unsigned char *pixel = frame + ((SCENE_HEIGHT - 1 - y) * SCENE_WIDTH + x) * 4;
  return near_channel(pixel[0], (unsigned char)(rgba >> 24)) &&
         near_channel(pixel[1], (unsigned char)(rgba >> 16)) &&
         near_channel(pixel[2], (unsigned char)(rgba >> 8)) &&
         near_channel(pixel[3], (unsigned char)rgba);
}

typedef struct GlCompressedUploadProbe {
  void *state;
  void *resource;
  void (*get_integer)(unsigned int, int *);
  unsigned int texture;
  unsigned int unit;
} GlCompressedUploadProbe;

static bool check_gl_compressed_upload_binding(void *opaque) {
  GlCompressedUploadProbe *probe = opaque;
  int unit = 0, texture = 0;
  probe->get_integer(0x84e0u, &unit);    /* GL_ACTIVE_TEXTURE */
  probe->get_integer(0x8069u, &texture); /* GL_TEXTURE_BINDING_2D */
  return (unsigned int)unit == probe->unit && (unsigned int)texture == probe->texture &&
         !flight_upload_gl_compressed_image(probe->state, probe->resource, false);
}

static int verify_gl_compressed_texture_upload(FlightSdlGlHost *host, void *state, void *target,
                                               const FlightNode *root) {
  static const char *const candidates[] = {
      "notAFormat", "bc1", "etc2Rgb", "bc3", "etc2Rgba", "bc7", "astc4x4",
  };
  const size_t candidate_count = sizeof(candidates) / sizeof(candidates[0]);

  /* A blend mode registered from C: destination times source alpha. GlBlendFactor values are the C
     ABI: ZERO is 4 and SRC_ALPHA is 8. */
  void *alpha_blend = flight_create_gl_blend_realization();
  CHECK(alpha_blend != NULL);
  CHECK(flight_get_gl_blend_realization_src(alpha_blend) == 1u);
  CHECK(flight_set_gl_blend_realization_src(alpha_blend, 4u));
  CHECK(flight_set_gl_blend_realization_dst(alpha_blend, 8u));
  CHECK(!flight_set_gl_blend_realization_dst(alpha_blend, 10u));
  CHECK(flight_register_gl_blend_mode(state, "acme.Alpha", alpha_blend));
  CHECK(!flight_register_gl_blend_mode(state, NULL, alpha_blend));
  CHECK(!flight_register_gl_blend_mode(state, "acme.Alpha", NULL));
  CHECK(!flight_register_gl_blend_mode(NULL, "acme.Alpha", alpha_blend));
  flight_free_gl_blend_realization(alpha_blend);

  CHECK(flight_select_gl_compressed_texture_format(NULL, candidates, candidate_count) == SIZE_MAX);
  CHECK(flight_select_gl_compressed_texture_format(state, NULL, candidate_count) == SIZE_MAX);
  size_t selected =
      flight_select_gl_compressed_texture_format(state, candidates, candidate_count);
  CHECK(selected > 0 && selected < candidate_count);

  const char *ordered[] = {NULL, "invalid", candidates[selected], candidates[selected]};
  CHECK(flight_select_gl_compressed_texture_format(state, ordered, 4) == 2);
  const char *format = candidates[selected];
  size_t byte_length =
      strcmp(format, "bc1") == 0 || strcmp(format, "etc2Rgb") == 0 ? 8 : 16;
  const uint8_t block[16] = {
      0x00, 0xf8, 0xe0, 0x07, 0x00, 0x55, 0xaa, 0xff,
      0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe,
  };
  void *container = flight_create_texture_container(format);
  void *payload = flight_create_uint8_array_ref((void *)block, byte_length);
  CHECK(container != NULL && payload != NULL);
  CHECK(!flight_configure_texture_container_single_2d_level(NULL, 4, 4, byte_length));
  CHECK(!flight_configure_texture_container_single_2d_level(container, 4, 4, 0));
  CHECK(flight_configure_texture_container_single_2d_level(container, 4, 4, byte_length));

  void *compressed = flight_create_compressed_image_data(container, payload);
  CHECK(compressed != NULL);
  flight_free_texture_container(container);
  flight_free_uint8_array_ref(payload);
  void *resource = flight_create_compressed_image_resource(compressed);
  CHECK(resource != NULL);
  flight_free_compressed_image_data_arc(compressed);

  flight_register_gl_compressed_texture_upload(state, false);
  CHECK(!flight_upload_gl_compressed_image(state, resource, false));
  flight_register_gl_compressed_texture_upload(state, true);

  void (*active_texture)(unsigned int) =
      (void (*)(unsigned int))SDL_GL_GetProcAddress("glActiveTexture");
  void (*bind_texture)(unsigned int, unsigned int) =
      (void (*)(unsigned int, unsigned int))SDL_GL_GetProcAddress("glBindTexture");
  void (*gen_textures)(int, unsigned int *) =
      (void (*)(int, unsigned int *))SDL_GL_GetProcAddress("glGenTextures");
  void (*delete_textures)(int, const unsigned int *) =
      (void (*)(int, const unsigned int *))SDL_GL_GetProcAddress("glDeleteTextures");
  GlCompressedUploadProbe probe = {
      .state = state,
      .resource = resource,
      .get_integer = (void (*)(unsigned int, int *))SDL_GL_GetProcAddress("glGetIntegerv"),
      .unit = 0x84c1u, /* GL_TEXTURE1 */
  };
  CHECK(active_texture && bind_texture && gen_textures && delete_textures && probe.get_integer);

  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  CHECK(proxies != NULL && flight_prepare_gl_scene_2d_render(state, proxies, root));
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);

  int previous_unit = 0, previous_texture = 0;
  probe.get_integer(0x84e0u, &previous_unit);
  active_texture(probe.unit);
  probe.get_integer(0x8069u, &previous_texture);
  gen_textures(1, &probe.texture);
  CHECK(probe.texture != 0);
  bind_texture(0x0de1u, probe.texture); /* GL_TEXTURE_2D */
  CHECK(flight_with_gl_custom_draw(state, check_gl_compressed_upload_binding, &probe));
  CHECK(flight_upload_gl_compressed_image(state, resource, false));
  CHECK(flight_upload_gl_compressed_image(state, resource, true));
  CHECK(flight_with_gl_custom_draw(state, check_gl_compressed_upload_binding, &probe));
  bind_texture(0x0de1u, (unsigned int)previous_texture);
  delete_textures(1, &probe.texture);
  active_texture((unsigned int)previous_unit);

  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_register_gl_compressed_texture_upload(state, false);
  CHECK(!flight_upload_gl_compressed_image(state, resource, false));
  CHECK(!flight_upload_gl_compressed_image(NULL, resource, false));
  CHECK(!flight_upload_gl_compressed_image(state, NULL, false));

  flight_free_compressed_image_resource_ref(resource);
  return 0;
}

static bool clear_gl_effect_target(void *target, float red, float green, float blue, float alpha) {
  void *clear = flight_create_render_target_clear_color(red, green, blue, alpha);
  bool cleared = clear != NULL && flight_clear_gl_render_target(target, clear);
  flight_free_render_target_clear(clear);
  return cleared;
}

static bool read_gl_effect_pixel(void *state, void *target, int x, int y, uint8_t pixel[4]) {
  return flight_read_gl_render_target_pixels(state, target, x, y, 1, 1, pixel, 4);
}

static bool read_gl_effect_image(void *state, void *target, uint8_t pixels[8 * 8 * 4]) {
  return flight_read_gl_render_target_pixels(state, target, 0, 0, 8, 8, pixels, 8 * 8 * 4);
}

static unsigned int gl_effect_red_range(const uint8_t pixels[8 * 8 * 4]) {
  uint8_t minimum = 255;
  uint8_t maximum = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    uint8_t red = pixels[index * 4];
    minimum = red < minimum ? red : minimum;
    maximum = red > maximum ? red : maximum;
  }
  return (unsigned int)maximum - minimum;
}

static unsigned int gl_effect_changed_red_pixels(const uint8_t before[8 * 8 * 4],
                                                 const uint8_t after[8 * 8 * 4],
                                                 unsigned int threshold) {
  unsigned int changed = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    if ((unsigned int)abs((int)before[index * 4] - (int)after[index * 4]) > threshold) {
      changed += 1;
    }
  }
  return changed;
}

static unsigned int gl_effect_brightened_red_pixels(const uint8_t before[8 * 8 * 4],
                                                    const uint8_t after[8 * 8 * 4],
                                                    unsigned int threshold) {
  unsigned int brightened = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    if ((unsigned int)after[index * 4] > (unsigned int)before[index * 4] + threshold) {
      brightened += 1;
    }
  }
  return brightened;
}

static unsigned int gl_effect_chromatic_pixels(const uint8_t pixels[8 * 8 * 4],
                                               unsigned int threshold) {
  unsigned int chromatic = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    const uint8_t *pixel = &pixels[index * 4];
    if ((unsigned int)abs((int)pixel[0] - (int)pixel[1]) > threshold ||
        (unsigned int)abs((int)pixel[1] - (int)pixel[2]) > threshold) {
      chromatic += 1;
    }
  }
  return chromatic;
}

static unsigned int gl_effect_colored_pixels_in_alpha_region(
    const uint8_t mask[8 * 8 * 4], const uint8_t pixels[8 * 8 * 4], bool inside,
    size_t color_channel, unsigned int threshold) {
  unsigned int colored = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    bool mask_inside = mask[index * 4 + 3] > 128;
    if (mask_inside == inside && pixels[index * 4 + color_channel] > threshold &&
        pixels[index * 4 + 3] > threshold) {
      colored += 1;
    }
  }
  return colored;
}

static unsigned int gl_effect_channel_range_in_alpha_region(
    const uint8_t mask[8 * 8 * 4], const uint8_t pixels[8 * 8 * 4], size_t color_channel) {
  uint8_t minimum = 255;
  uint8_t maximum = 0;
  unsigned int samples = 0;
  for (size_t index = 0; index < 8 * 8; ++index) {
    if (mask[index * 4 + 3] > 128) {
      uint8_t value = pixels[index * 4 + color_channel];
      minimum = value < minimum ? value : minimum;
      maximum = value > maximum ? value : maximum;
      samples += 1;
    }
  }
  return samples == 0 ? 0 : (unsigned int)maximum - minimum;
}

static int verify_gl_effect_runner_dispatch(void *state) {
  void *source = flight_create_gl_velocity_target(state, 8.0, 8.0);
  void *destination = flight_create_gl_velocity_target(state, 8.0, 8.0);
  void *scratch = flight_create_gl_velocity_target(state, 8.0, 8.0);
  CHECK(source != NULL && destination != NULL && scratch != NULL);

  void *posterize = flight_create_posterize_effect();
  void *posterize_effect = flight_upcast_posterize_effect(posterize);
  const FlightBuiltinGlEffectRunner *posterize_runner =
      flight_get_gl_posterize_effect_runner();
  CHECK(posterize != NULL && posterize_effect != NULL && posterize_runner != NULL);
  CHECK(flight_set_posterize_effect_levels(posterize, 4.0f));
  CHECK(clear_gl_effect_target(source, 0.6f, 0.4f, 0.2f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 1.0f, 1.0f));
  CHECK(!flight_apply_registered_gl_effect(state, "flight.ffi.Posterize", source, destination,
                                            posterize_effect));
  flight_register_gl_effect(state, "flight.ffi.Posterize", posterize_runner, NULL);
  CHECK(!flight_apply_registered_gl_effect(state, "flight.ffi.Posterize", source, source,
                                            posterize_effect));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Posterize", source, destination,
                                           posterize_effect));
  uint8_t posterize_source[4] = {0};
  uint8_t posterized[4] = {0};
  CHECK(read_gl_effect_pixel(state, source, 4, 4, posterize_source));
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, posterized));
  CHECK(posterized[0] > posterize_source[0] + 10 &&
        posterized[1] + 10 < posterize_source[1] && posterized[2] < 10 &&
        near_channel(posterized[3], 255));

  void *vignette = flight_create_vignette_effect();
  void *vignette_effect = flight_upcast_vignette_effect(vignette);
  const FlightBuiltinGlEffectRunner *vignette_runner = flight_get_gl_vignette_effect_runner();
  CHECK(vignette != NULL && vignette_effect != NULL && vignette_runner != NULL);
  flight_register_gl_effect(state, "flight.ffi.Vignette", vignette_runner, NULL);
  CHECK(clear_gl_effect_target(source, 1.0f, 1.0f, 1.0f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Vignette", source, destination,
                                           vignette_effect));
  uint8_t vignette_center[4] = {0};
  uint8_t vignette_corner[4] = {0};
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, vignette_center));
  CHECK(read_gl_effect_pixel(state, destination, 0, 0, vignette_corner));
  CHECK(vignette_center[0] > 220 && vignette_center[0] > vignette_corner[0] + 80);

  void *blur = flight_create_blur_effect();
  void *blur_effect = flight_upcast_blur_effect(blur);
  const FlightBuiltinGlEffectRunner *blur_runner = flight_get_gl_blur_effect_runner();
  CHECK(blur != NULL && blur_effect != NULL && blur_runner != NULL);
  CHECK(flight_set_blur_effect_blur_x(blur, 1.0));
  CHECK(flight_set_blur_effect_blur_y(blur, 1.0));
  flight_register_gl_effect(state, "flight.ffi.Blur", blur_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Blur", destination, scratch,
                                           blur_effect));
  uint8_t blurred_center[4] = {0};
  uint8_t blurred_corner[4] = {0};
  CHECK(read_gl_effect_pixel(state, scratch, 4, 4, blurred_center));
  CHECK(read_gl_effect_pixel(state, scratch, 0, 0, blurred_corner));
  CHECK(blurred_center[0] + 5 < vignette_center[0]);
  CHECK(blurred_corner[0] > vignette_corner[0] + 5);

  void *bloom = flight_create_bloom_effect();
  void *bloom_effect = flight_upcast_bloom_effect(bloom);
  const FlightBuiltinGlEffectRunner *bloom_runner = flight_get_gl_bloom_effect_runner();
  CHECK(bloom != NULL && bloom_effect != NULL && bloom_runner != NULL);
  CHECK(flight_set_bloom_effect_threshold(bloom, 0.1f));
  CHECK(flight_set_bloom_effect_intensity(bloom, 1.0f));
  CHECK(flight_set_bloom_effect_radius(bloom, 1.0));
  flight_register_gl_effect(state, "flight.ffi.Bloom", bloom_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.25f, 0.25f, 0.25f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Bloom", source, destination,
                                           bloom_effect));
  uint8_t bloomed[4] = {0};
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, bloomed));
  CHECK(bloomed[0] > 100 && bloomed[1] > 100 && bloomed[2] > 100);

  void *white_balance = flight_create_white_balance_effect();
  void *white_balance_effect = flight_upcast_white_balance_effect(white_balance);
  const FlightBuiltinGlEffectRunner *white_balance_runner =
      flight_get_gl_white_balance_effect_runner();
  CHECK(white_balance != NULL && white_balance_effect != NULL && white_balance_runner != NULL);
  CHECK(flight_set_white_balance_effect_temperature(white_balance, 0.5f));
  CHECK(flight_set_white_balance_effect_tint(white_balance, 0.5f));
  flight_register_gl_effect(state, "flight.ffi.WhiteBalance", white_balance_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.5f, 0.5f, 0.5f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.WhiteBalance", source, destination,
                                           white_balance_effect));
  uint8_t balanced_source[4] = {0};
  uint8_t balanced[4] = {0};
  CHECK(read_gl_effect_pixel(state, source, 4, 4, balanced_source));
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, balanced));
  CHECK(balanced[0] > balanced_source[0] + 40 && balanced[1] > balanced_source[1] + 40 &&
        balanced[2] + 40 < balanced_source[2] && near_channel(balanced[3], 255));

  void *tone_map = flight_create_tone_map_effect();
  void *tone_map_effect = flight_upcast_tone_map_effect(tone_map);
  const FlightBuiltinGlEffectRunner *tone_map_runner = flight_get_gl_tone_map_effect_runner();
  CHECK(tone_map != NULL && tone_map_effect != NULL && tone_map_runner != NULL);
  CHECK(flight_set_tone_map_effect_exposure(tone_map, 0.25f));
  flight_register_gl_effect(state, "flight.ffi.ToneMap", tone_map_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.8f, 0.8f, 0.8f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 1.0f, 1.0f, 1.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.ToneMap", source, destination,
                                           tone_map_effect));
  uint8_t tone_map_source[4] = {0};
  uint8_t tone_mapped[4] = {0};
  CHECK(read_gl_effect_pixel(state, source, 4, 4, tone_map_source));
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, tone_mapped));
  CHECK(tone_mapped[0] + 80 < tone_map_source[0] && tone_mapped[1] + 80 < tone_map_source[1] &&
        tone_mapped[2] + 80 < tone_map_source[2] && near_channel(tone_mapped[3], 255));

  void *dither = flight_create_dither_effect();
  void *dither_effect = flight_upcast_dither_effect(dither);
  const FlightBuiltinGlEffectRunner *dither_runner = flight_get_gl_dither_effect_runner();
  CHECK(dither != NULL && dither_effect != NULL && dither_runner != NULL);
  CHECK(flight_set_dither_effect_levels(dither, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Dither", dither_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.5f, 0.5f, 0.5f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Dither", source, destination,
                                           dither_effect));
  uint8_t dither_low[4] = {0};
  uint8_t dither_high[4] = {0};
  CHECK(read_gl_effect_pixel(state, destination, 0, 0, dither_low));
  CHECK(read_gl_effect_pixel(state, destination, 1, 0, dither_high));
  CHECK(abs((int)dither_low[0] - (int)dither_high[0]) > 200 &&
        dither_low[0] == dither_low[1] && dither_low[1] == dither_low[2] &&
        dither_high[0] == dither_high[1] && dither_high[1] == dither_high[2]);

  void *scanlines = flight_create_scanlines_effect();
  void *scanlines_effect = flight_upcast_scanlines_effect(scanlines);
  const FlightBuiltinGlEffectRunner *scanlines_runner = flight_get_gl_scanlines_effect_runner();
  CHECK(scanlines != NULL && scanlines_effect != NULL && scanlines_runner != NULL);
  CHECK(flight_set_scanlines_effect_count(scanlines, 8.0f));
  CHECK(flight_set_scanlines_effect_intensity(scanlines, 1.0f));
  flight_register_gl_effect(state, "flight.ffi.Scanlines", scanlines_runner, NULL);
  CHECK(clear_gl_effect_target(source, 1.0f, 1.0f, 1.0f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Scanlines", source, destination,
                                           scanlines_effect));
  uint8_t scanline_dark[4] = {0};
  uint8_t scanline_light[4] = {0};
  CHECK(read_gl_effect_pixel(state, destination, 4, 0, scanline_dark));
  CHECK(read_gl_effect_pixel(state, destination, 4, 1, scanline_light));
  CHECK(abs((int)scanline_dark[0] - (int)scanline_light[0]) > 150 &&
        near_channel(scanline_dark[3], 255) && near_channel(scanline_light[3], 255));

  void *film_grain = flight_create_film_grain_effect();
  void *film_grain_effect = flight_upcast_film_grain_effect(film_grain);
  const FlightBuiltinGlEffectRunner *film_grain_runner =
      flight_get_gl_film_grain_effect_runner();
  CHECK(film_grain != NULL && film_grain_effect != NULL && film_grain_runner != NULL);
  CHECK(flight_set_film_grain_effect_intensity(film_grain, 0.8f));
  CHECK(flight_set_film_grain_effect_size(film_grain, 1.0));
  CHECK(flight_set_film_grain_effect_seed(film_grain, 0.5f));
  flight_register_gl_effect(state, "flight.ffi.FilmGrain", film_grain_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.5f, 0.5f, 0.5f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.FilmGrain", source, destination,
                                           film_grain_effect));
  uint8_t grain_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, destination, grain_pixels));
  CHECK(gl_effect_red_range(grain_pixels) > 150);

  void *chromatic_aberration = flight_create_chromatic_aberration_effect();
  void *chromatic_aberration_effect =
      flight_upcast_chromatic_aberration_effect(chromatic_aberration);
  const FlightBuiltinGlEffectRunner *chromatic_aberration_runner =
      flight_get_gl_chromatic_aberration_effect_runner();
  CHECK(chromatic_aberration != NULL && chromatic_aberration_effect != NULL &&
        chromatic_aberration_runner != NULL);
  CHECK(flight_set_chromatic_aberration_effect_intensity(chromatic_aberration, 0.125f));
  CHECK(flight_set_chromatic_aberration_effect_radial(chromatic_aberration, false));
  flight_register_gl_effect(state, "flight.ffi.ChromaticAberration", chromatic_aberration_runner,
                            NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.ChromaticAberration", destination,
                                           scratch, chromatic_aberration_effect));
  uint8_t chromatic_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, chromatic_pixels));
  CHECK(gl_effect_chromatic_pixels(chromatic_pixels, 30) > 32);

  void *lens_distortion = flight_create_lens_distortion_effect();
  void *lens_distortion_effect = flight_upcast_lens_distortion_effect(lens_distortion);
  const FlightBuiltinGlEffectRunner *lens_distortion_runner =
      flight_get_gl_lens_distortion_effect_runner();
  CHECK(lens_distortion != NULL && lens_distortion_effect != NULL &&
        lens_distortion_runner != NULL);
  CHECK(flight_set_lens_distortion_effect_amount(lens_distortion, 1.0f));
  CHECK(flight_set_lens_distortion_effect_scale(lens_distortion, 1.0f));
  flight_register_gl_effect(state, "flight.ffi.LensDistortion", lens_distortion_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.LensDistortion", destination,
                                           scratch, lens_distortion_effect));
  uint8_t distorted_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, distorted_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, distorted_pixels, 30) > 20);

  void *median = flight_create_median_effect();
  void *median_effect = flight_upcast_median_effect(median);
  const FlightBuiltinGlEffectRunner *median_runner = flight_get_gl_median_effect_runner();
  CHECK(median != NULL && median_effect != NULL && median_runner != NULL);
  CHECK(flight_set_median_effect_radius(median, 1.0));
  flight_register_gl_effect(state, "flight.ffi.Median", median_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Median", destination, scratch,
                                           median_effect));
  uint8_t median_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, median_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, median_pixels, 30) > 20);

  void *sharpen = flight_create_sharpen_effect();
  void *sharpen_effect = flight_upcast_sharpen_effect(sharpen);
  const FlightBuiltinGlEffectRunner *sharpen_runner = flight_get_gl_sharpen_effect_runner();
  CHECK(sharpen != NULL && sharpen_effect != NULL && sharpen_runner != NULL);
  CHECK(flight_set_sharpen_effect_amount(sharpen, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Sharpen", sharpen_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Sharpen", destination, scratch,
                                           sharpen_effect));
  uint8_t sharpened_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, sharpened_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, sharpened_pixels, 30) > 20);

  void *outline = flight_create_outline_effect();
  void *outline_effect = flight_upcast_outline_effect(outline);
  const FlightBuiltinGlEffectRunner *outline_runner = flight_get_gl_outline_effect_runner();
  CHECK(outline != NULL && outline_effect != NULL && outline_runner != NULL);
  CHECK(flight_set_outline_effect_threshold(outline, 0.05f));
  CHECK(flight_set_outline_effect_thickness(outline, 1.0));
  CHECK(flight_set_outline_effect_color(outline, 0xff0000ffu));
  flight_register_gl_effect(state, "flight.ffi.Outline", outline_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Outline", destination, scratch,
                                           outline_effect));
  uint8_t outline_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, outline_pixels));
  CHECK(gl_effect_chromatic_pixels(outline_pixels, 80) > 32);

  void *kuwahara = flight_create_kuwahara_effect();
  void *kuwahara_effect = flight_upcast_kuwahara_effect(kuwahara);
  const FlightBuiltinGlEffectRunner *kuwahara_runner = flight_get_gl_kuwahara_effect_runner();
  CHECK(kuwahara != NULL && kuwahara_effect != NULL && kuwahara_runner != NULL);
  CHECK(flight_set_kuwahara_effect_radius(kuwahara, 4.0));
  flight_register_gl_effect(state, "flight.ffi.Kuwahara", kuwahara_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Kuwahara", destination, scratch,
                                           kuwahara_effect));
  uint8_t kuwahara_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, kuwahara_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, kuwahara_pixels, 30) > 24);

  void *sketch = flight_create_sketch_effect();
  void *sketch_effect = flight_upcast_sketch_effect(sketch);
  const FlightBuiltinGlEffectRunner *sketch_runner = flight_get_gl_sketch_effect_runner();
  CHECK(sketch != NULL && sketch_effect != NULL && sketch_runner != NULL);
  CHECK(flight_set_sketch_effect_strength(sketch, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Sketch", sketch_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Sketch", destination, scratch,
                                           sketch_effect));
  uint8_t sketch_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, sketch_pixels));
  CHECK(gl_effect_red_range(sketch_pixels) > 60 &&
        gl_effect_changed_red_pixels(grain_pixels, sketch_pixels, 30) > 48);

  void *glitch = flight_create_glitch_effect();
  void *glitch_effect = flight_upcast_glitch_effect(glitch);
  const FlightBuiltinGlEffectRunner *glitch_runner = flight_get_gl_glitch_effect_runner();
  CHECK(glitch != NULL && glitch_effect != NULL && glitch_runner != NULL);
  CHECK(flight_set_glitch_effect_intensity(glitch, 1.0f));
  CHECK(flight_set_glitch_effect_block_size(glitch, 2.0));
  CHECK(flight_set_glitch_effect_color_shift(glitch, 2.0));
  CHECK(flight_set_glitch_effect_seed(glitch, 0.25f));
  flight_register_gl_effect(state, "flight.ffi.Glitch", glitch_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Glitch", destination, scratch,
                                           glitch_effect));
  uint8_t glitch_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, glitch_pixels));
  CHECK(gl_effect_chromatic_pixels(glitch_pixels, 30) > 16 &&
        gl_effect_changed_red_pixels(grain_pixels, glitch_pixels, 30) > 32);

  void *directional_blur = flight_create_directional_blur_effect();
  void *directional_blur_effect = flight_upcast_directional_blur_effect(directional_blur);
  const FlightBuiltinGlEffectRunner *directional_blur_runner =
      flight_get_gl_directional_blur_effect_runner();
  CHECK(directional_blur != NULL && directional_blur_effect != NULL &&
        directional_blur_runner != NULL);
  CHECK(flight_set_directional_blur_effect_angle(directional_blur, 0.0));
  CHECK(flight_set_directional_blur_effect_length(directional_blur, 8.0));
  CHECK(flight_set_directional_blur_effect_samples(directional_blur, 16.0f));
  flight_register_gl_effect(state, "flight.ffi.DirectionalBlur", directional_blur_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.DirectionalBlur", destination,
                                           scratch, directional_blur_effect));
  uint8_t directional_blur_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, directional_blur_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, directional_blur_pixels, 30) > 24);

  void *radial_blur = flight_create_radial_blur_effect();
  void *radial_blur_effect = flight_upcast_radial_blur_effect(radial_blur);
  const FlightBuiltinGlEffectRunner *radial_blur_runner =
      flight_get_gl_radial_blur_effect_runner();
  CHECK(radial_blur != NULL && radial_blur_effect != NULL && radial_blur_runner != NULL);
  CHECK(flight_set_radial_blur_effect_center_x(radial_blur, 0.5f));
  CHECK(flight_set_radial_blur_effect_center_y(radial_blur, 0.5f));
  CHECK(flight_set_radial_blur_effect_strength(radial_blur, 1.0f));
  CHECK(flight_set_radial_blur_effect_samples(radial_blur, 16.0f));
  flight_register_gl_effect(state, "flight.ffi.RadialBlur", radial_blur_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.RadialBlur", destination, scratch,
                                           radial_blur_effect));
  uint8_t radial_blur_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, radial_blur_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, radial_blur_pixels, 30) > 24);

  void *tilt_shift = flight_create_tilt_shift_effect();
  void *tilt_shift_effect = flight_upcast_tilt_shift_effect(tilt_shift);
  const FlightBuiltinGlEffectRunner *tilt_shift_runner =
      flight_get_gl_tilt_shift_effect_runner();
  CHECK(tilt_shift != NULL && tilt_shift_effect != NULL && tilt_shift_runner != NULL);
  CHECK(flight_set_tilt_shift_effect_center(tilt_shift, 0.25f));
  CHECK(flight_set_tilt_shift_effect_width(tilt_shift, 0.1f));
  CHECK(flight_set_tilt_shift_effect_blur(tilt_shift, 4.0));
  flight_register_gl_effect(state, "flight.ffi.TiltShift", tilt_shift_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.TiltShift", destination, scratch,
                                           tilt_shift_effect));
  uint8_t tilt_shift_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, tilt_shift_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, tilt_shift_pixels, 30) > 16);

  void *god_rays = flight_create_god_rays_effect();
  void *god_rays_effect = flight_upcast_god_rays_effect(god_rays);
  const FlightBuiltinGlEffectRunner *god_rays_runner = flight_get_gl_god_rays_effect_runner();
  CHECK(god_rays != NULL && god_rays_effect != NULL && god_rays_runner != NULL);
  CHECK(flight_set_god_rays_effect_center_x(god_rays, 0.5f));
  CHECK(flight_set_god_rays_effect_center_y(god_rays, 0.5f));
  CHECK(flight_set_god_rays_effect_density(god_rays, 1.0f));
  CHECK(flight_set_god_rays_effect_decay(god_rays, 0.9f));
  CHECK(flight_set_god_rays_effect_weight(god_rays, 0.5f));
  CHECK(flight_set_god_rays_effect_exposure(god_rays, 0.8f));
  CHECK(flight_set_god_rays_effect_samples(god_rays, 16.0f));
  flight_register_gl_effect(state, "flight.ffi.GodRays", god_rays_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.GodRays", destination, scratch,
                                           god_rays_effect));
  uint8_t god_rays_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, god_rays_pixels));
  CHECK(gl_effect_brightened_red_pixels(grain_pixels, god_rays_pixels, 30) > 24);

  float convolution_matrix[] = {
      -1.0f, -1.0f, -1.0f, -1.0f, 8.0f, -1.0f, -1.0f, -1.0f, -1.0f,
  };
  void *convolution = flight_create_convolution_effect();
  void *convolution_effect = flight_upcast_convolution_effect(convolution);
  const FlightBuiltinGlEffectRunner *convolution_runner =
      flight_get_gl_convolution_effect_runner();
  CHECK(convolution != NULL && convolution_effect != NULL && convolution_runner != NULL);
  CHECK(flight_set_convolution_effect_matrix(convolution, convolution_matrix, 9));
  CHECK(flight_set_convolution_effect_matrix_x(convolution, 3.0) == 3.0);
  CHECK(flight_set_convolution_effect_matrix_y(convolution, 3.0) == 3.0);
  CHECK(flight_set_convolution_effect_bias(convolution, 128.0f));
  flight_register_gl_effect(state, "flight.ffi.Convolution", convolution_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Convolution", destination, scratch,
                                           convolution_effect));
  uint8_t convolution_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, convolution_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, convolution_pixels, 30) > 24);

  void *fxaa = flight_create_fxaa_effect();
  void *fxaa_effect = flight_upcast_fxaa_effect(fxaa);
  const FlightBuiltinGlEffectRunner *fxaa_runner = flight_get_gl_fxaa_effect_runner();
  CHECK(fxaa != NULL && fxaa_effect != NULL && fxaa_runner != NULL);
  CHECK(flight_set_fxaa_effect_edge_threshold(fxaa, 0.0f));
  flight_register_gl_effect(state, "flight.ffi.Fxaa", fxaa_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Fxaa", destination, scratch,
                                           fxaa_effect));
  uint8_t fxaa_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, fxaa_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, fxaa_pixels, 10) > 8);

  void *smaa = flight_create_smaa_effect();
  void *smaa_effect = flight_upcast_smaa_effect(smaa);
  const FlightBuiltinGlEffectRunner *smaa_runner = flight_get_gl_smaa_effect_runner();
  CHECK(smaa != NULL && smaa_effect != NULL && smaa_runner != NULL);
  CHECK(flight_set_smaa_effect_threshold(smaa, 0.0f));
  flight_register_gl_effect(state, "flight.ffi.Smaa", smaa_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Smaa", destination, scratch,
                                           smaa_effect));
  uint8_t smaa_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, smaa_pixels));
  CHECK(gl_effect_changed_red_pixels(grain_pixels, smaa_pixels, 10) > 16);

  void *bevel = flight_create_bevel_effect();
  void *bevel_effect = flight_upcast_bevel_effect(bevel);
  const FlightBuiltinGlEffectRunner *bevel_runner = flight_get_gl_bevel_effect_runner();
  CHECK(bevel != NULL && bevel_effect != NULL && bevel_runner != NULL);
  CHECK(flight_set_bevel_effect_angle(bevel, 0.0));
  CHECK(flight_set_bevel_effect_bevel_type(bevel, 0));
  CHECK(flight_set_bevel_effect_blur_x(bevel, 0.0));
  CHECK(flight_set_bevel_effect_blur_y(bevel, 0.0));
  CHECK(flight_set_bevel_effect_distance(bevel, 2.0));
  CHECK(flight_set_bevel_effect_highlight_color(bevel, UINT32_C(0xff0000ff)));
  CHECK(flight_set_bevel_effect_shadow_color(bevel, UINT32_C(0x0000ffff)));
  CHECK(flight_set_bevel_effect_source_mode(bevel, 1));
  CHECK(flight_set_bevel_effect_strength(bevel, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Bevel", bevel_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Bevel", destination, scratch,
                                           bevel_effect));
  uint8_t bevel_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, bevel_pixels));
  CHECK(gl_effect_chromatic_pixels(bevel_pixels, 80) > 16);

  void *pixelate = flight_create_pixelate_effect();
  void *pixelate_effect = flight_upcast_pixelate_effect(pixelate);
  const FlightBuiltinGlEffectRunner *pixelate_runner = flight_get_gl_pixelate_effect_runner();
  CHECK(pixelate != NULL && pixelate_effect != NULL && pixelate_runner != NULL);
  CHECK(flight_set_pixelate_effect_size(pixelate, 2.0));
  flight_register_gl_effect(state, "flight.ffi.Pixelate", pixelate_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Pixelate", destination, scratch,
                                           pixelate_effect));
  uint8_t pixelated[8 * 8 * 4] = {0};
  uint8_t pixelated_block_start[4] = {0};
  uint8_t pixelated_block_end[4] = {0};
  CHECK(read_gl_effect_image(state, scratch, pixelated));
  CHECK(read_gl_effect_pixel(state, scratch, 0, 0, pixelated_block_start));
  CHECK(read_gl_effect_pixel(state, scratch, 1, 1, pixelated_block_end));
  CHECK(gl_effect_red_range(pixelated) > 50 &&
        near_channel(pixelated_block_start[0], pixelated_block_end[0]));

  void *halftone = flight_create_halftone_effect();
  void *halftone_effect = flight_upcast_halftone_effect(halftone);
  const FlightBuiltinGlEffectRunner *halftone_runner = flight_get_gl_halftone_effect_runner();
  CHECK(halftone != NULL && halftone_effect != NULL && halftone_runner != NULL);
  CHECK(flight_set_halftone_effect_scale(halftone, 4.0));
  CHECK(flight_set_halftone_effect_angle(halftone, 0.0));
  flight_register_gl_effect(state, "flight.ffi.Halftone", halftone_runner, NULL);
  CHECK(clear_gl_effect_target(source, 0.5f, 0.5f, 0.5f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Halftone", source, destination,
                                           halftone_effect));
  uint8_t halftone_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, destination, halftone_pixels));
  CHECK(gl_effect_red_range(halftone_pixels) > 100);

  void *crt = flight_create_crt_effect();
  void *crt_effect = flight_upcast_crt_effect(crt);
  const FlightBuiltinGlEffectRunner *crt_runner = flight_get_gl_crt_effect_runner();
  CHECK(crt != NULL && crt_effect != NULL && crt_runner != NULL);
  CHECK(flight_set_crt_effect_curvature(crt, 0.0f));
  CHECK(flight_set_crt_effect_scanline_intensity(crt, 1.0f));
  CHECK(flight_set_crt_effect_vignette(crt, 0.0f));
  CHECK(flight_set_crt_effect_aberration(crt, 0.0f));
  flight_register_gl_effect(state, "flight.ffi.Crt", crt_runner, NULL);
  CHECK(clear_gl_effect_target(source, 1.0f, 1.0f, 1.0f, 1.0f));
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Crt", source, destination,
                                           crt_effect));
  uint8_t crt_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, destination, crt_pixels));
  CHECK(gl_effect_red_range(crt_pixels) > 200);

  void *custom_shader = flight_create_custom_shader_effect();
  void *custom_shader_effect = flight_upcast_custom_shader_effect(custom_shader);
  const FlightBuiltinGlEffectRunner *custom_shader_runner =
      flight_get_gl_custom_shader_effect_runner();
  const FlightBuiltinGlEffectResolver *custom_shader_resolver =
      flight_get_is_gl_custom_shader_effect_resolvable();
  CHECK(custom_shader != NULL && custom_shader_effect != NULL && custom_shader_runner != NULL &&
        custom_shader_resolver != NULL);
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.alpha-mask"));
  flight_register_gl_custom_shader_source(
      state, "flight.ffi.alpha-mask",
      "#version 300 es\n"
      "precision highp float;\n"
      "in vec2 v_texCoord;\n"
      "out vec4 o_color;\n"
      "void main() {\n"
      "  vec2 delta = abs(v_texCoord - vec2(0.5));\n"
      "  float alpha = delta.x < 0.26 && delta.y < 0.26 ? 1.0 : 0.0;\n"
      "  o_color = vec4(alpha);\n"
      "}\n");
  flight_register_gl_effect(state, "flight.ffi.CustomShaderMask", custom_shader_runner,
                            custom_shader_resolver);
  CHECK(clear_gl_effect_target(destination, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CustomShaderMask", source,
                                           destination, custom_shader_effect));
  uint8_t custom_shader_center[4] = {0};
  uint8_t custom_shader_corner[4] = {0};
  uint8_t custom_shader_mask[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_pixel(state, destination, 4, 4, custom_shader_center));
  CHECK(read_gl_effect_pixel(state, destination, 0, 0, custom_shader_corner));
  CHECK(read_gl_effect_image(state, destination, custom_shader_mask));
  CHECK(custom_shader_center[0] > 240 && custom_shader_center[1] > 240 &&
        custom_shader_center[2] > 240 && custom_shader_center[3] > 240 &&
        custom_shader_corner[3] < 10);

  /* The mask is white in the middle and transparent at the edge. Repeating the shifted UV
   * samples its centre. Erasing with that alpha must remove the opaque destination. */
  flight_register_gl_custom_shader_source(
      state, "flight.ffi.repeat", "#version 300 es\nprecision highp float;"
      "in vec2 v_texCoord; uniform sampler2D u_texture0; out vec4 o_color;"
      "void main(){o_color=texture(u_texture0,v_texCoord + vec2(1.0,0.0));}");
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.repeat"));
  CHECK(flight_set_custom_shader_effect_input_sampling(custom_shader, "", "nearest", "repeat"));
  CHECK(!flight_set_custom_shader_effect_input_sampling(custom_shader, "", "bad", "clamp-to-edge"));
  CHECK(flight_set_custom_shader_effect_blend(custom_shader, "erase"));
  CHECK(!flight_set_custom_shader_effect_blend(custom_shader, "unknown"));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CustomShaderMask", destination,
                                           source, custom_shader_effect));
  uint8_t erased[4] = {0};
  CHECK(read_gl_effect_pixel(state, source, 4, 4, erased));
  CHECK(erased[3] == 0);

  /* Sample row zero before and after flipping a two-row bitmap on this sampler alone. */
  void *rows = flight_create_bitmap(1, 2, 0xff0000ff);
  flight_set_bitmap_pixel(rows, 0, 1, 0x0000ffff);
  void *shared_rows = flight_share_bitmap(rows);
  flight_free_bitmap_ref(rows);
  flight_set_custom_shader_effect_bitmap_input(custom_shader, "u_rows", shared_rows);
  flight_free_bitmap_ref(shared_rows);
  flight_register_gl_custom_shader_source(
      state, "flight.ffi.rows", "#version 300 es\nprecision highp float;"
      "in vec2 v_texCoord; uniform sampler2D u_rows; out vec4 o_color;"
      "void main(){o_color=texelFetch(u_rows,ivec2(v_texCoord),0);}");
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.rows"));
  CHECK(flight_set_custom_shader_effect_blend(custom_shader, "replace"));
  for (int flip = 0; flip < 3; ++flip) {
    flight_set_custom_shader_effect_bitmap_input_flip_y(custom_shader, "u_rows", flip == 1);
    CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CustomShaderMask", destination,
                                             source, custom_shader_effect));
    CHECK(read_gl_effect_pixel(state, source, 4, 4, erased));
    CHECK(erased[0] == (flip == 1 ? 0 : 255) && erased[2] == (flip == 1 ? 255 : 0));
  }

  /* The same source and opaque backdrop exercise the fixed-function presets on both backends. */
  flight_register_gl_custom_shader_source(
      state, "flight.ffi.blend", "#version 300 es\nprecision highp float;"
      "in vec2 v_texCoord; out vec4 o_color;"
      "void main(){o_color=vec4(0.25,v_texCoord.x,0.0,0.5);}");
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.blend"));
  const struct { const char *preset; int red; int alpha; } blends[] = {
      {"replace", 64, 128},
      {"premul", 128, 255},
      {"add", 191, 255},
      {"erase", 64, 128},
      {"straight-alpha", 96, 255},
      {"premultiplied-alpha", 128, 255},
      {"normal", 128, 255},
      {"multiply", 96, 255},
      {"screen", 159, 255},
      {"darken", 64, 128},
      {"lighten", 128, 255},
      {"subtract", 64, 128},
      {"replace", 64, 128},
  };
  for (size_t i = 0; i < sizeof blends / sizeof blends[0]; ++i) {
    CHECK(clear_gl_effect_target(source, 0.5f, 0.0f, 0.0f, 1.0f));
    CHECK(flight_set_custom_shader_effect_blend(custom_shader, blends[i].preset));
    CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CustomShaderMask", destination,
                                             source, custom_shader_effect));
    CHECK(read_gl_effect_pixel(state, source, 4, 4, erased));
    CHECK(abs(erased[0] - blends[i].red) <= 1 && abs(erased[3] - blends[i].alpha) <= 1);
  }
  CHECK(clear_gl_effect_target(source, 1.0f, 1.0f, 1.0f, 1.0f));

  void *drop_shadow = flight_create_drop_shadow_effect();
  void *drop_shadow_effect = flight_upcast_drop_shadow_effect(drop_shadow);
  const FlightBuiltinGlEffectRunner *drop_shadow_runner =
      flight_get_gl_drop_shadow_effect_runner();
  CHECK(drop_shadow != NULL && drop_shadow_effect != NULL && drop_shadow_runner != NULL);
  CHECK(flight_set_drop_shadow_effect_angle(drop_shadow, 0.0));
  CHECK(flight_set_drop_shadow_effect_blur_x(drop_shadow, 1.0));
  CHECK(flight_set_drop_shadow_effect_blur_y(drop_shadow, 1.0));
  CHECK(flight_set_drop_shadow_effect_color(drop_shadow, 0x00ff00ffu));
  CHECK(flight_set_drop_shadow_effect_distance(drop_shadow, 2.0));
  CHECK(flight_set_drop_shadow_effect_source_mode(drop_shadow, 1));
  flight_register_gl_effect(state, "flight.ffi.DropShadow", drop_shadow_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.DropShadow", destination, scratch,
                                           drop_shadow_effect));
  uint8_t drop_shadow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, drop_shadow_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, drop_shadow_pixels, false, 1,
                                                  32) > 0);

  uint32_t bevel_colors[] = {0xff0000, 0x00ff00};
  float bevel_alphas[] = {1.0f, 1.0f};
  float bevel_ratios[] = {0.0f, 255.0f};
  void *gradient_bevel = flight_create_gradient_bevel_effect();
  void *gradient_bevel_effect = flight_upcast_gradient_bevel_effect(gradient_bevel);
  const FlightBuiltinGlEffectRunner *gradient_bevel_runner =
      flight_get_gl_gradient_bevel_effect_runner();
  CHECK(gradient_bevel != NULL && gradient_bevel_effect != NULL &&
        gradient_bevel_runner != NULL);
  CHECK(flight_set_gradient_bevel_effect_colors(gradient_bevel, bevel_colors, 2));
  CHECK(flight_set_gradient_bevel_effect_alphas(gradient_bevel, bevel_alphas, 2));
  CHECK(flight_set_gradient_bevel_effect_ratios(gradient_bevel, bevel_ratios, 2));
  CHECK(flight_set_gradient_bevel_effect_angle(gradient_bevel, 0.0));
  CHECK(flight_set_gradient_bevel_effect_blur_x(gradient_bevel, 1.0));
  CHECK(flight_set_gradient_bevel_effect_blur_y(gradient_bevel, 1.0));
  CHECK(flight_set_gradient_bevel_effect_distance(gradient_bevel, 2.0));
  CHECK(flight_set_gradient_bevel_effect_source_mode(gradient_bevel, 1));
  flight_register_gl_effect(state, "flight.ffi.GradientBevel", gradient_bevel_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.GradientBevel", destination, scratch,
                                           gradient_bevel_effect));
  uint8_t gradient_bevel_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, gradient_bevel_pixels));
  CHECK(gl_effect_channel_range_in_alpha_region(custom_shader_mask, gradient_bevel_pixels, 0) >
        40);

  uint32_t glow_colors[] = {0x0000ff, 0xffff00};
  float glow_alphas[] = {0.0f, 1.0f};
  float glow_ratios[] = {0.0f, 255.0f};
  void *gradient_glow = flight_create_gradient_glow_effect();
  void *gradient_glow_effect = flight_upcast_gradient_glow_effect(gradient_glow);
  const FlightBuiltinGlEffectRunner *gradient_glow_runner =
      flight_get_gl_gradient_glow_effect_runner();
  CHECK(gradient_glow != NULL && gradient_glow_effect != NULL && gradient_glow_runner != NULL);
  CHECK(flight_set_gradient_glow_effect_colors(gradient_glow, glow_colors, 2));
  CHECK(flight_set_gradient_glow_effect_alphas(gradient_glow, glow_alphas, 2));
  CHECK(flight_set_gradient_glow_effect_ratios(gradient_glow, glow_ratios, 2));
  CHECK(flight_set_gradient_glow_effect_blur_x(gradient_glow, 2.0));
  CHECK(flight_set_gradient_glow_effect_blur_y(gradient_glow, 2.0));
  CHECK(flight_set_gradient_glow_effect_source_mode(gradient_glow, 1));
  flight_register_gl_effect(state, "flight.ffi.GradientGlow", gradient_glow_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.GradientGlow", destination, scratch,
                                           gradient_glow_effect));
  uint8_t gradient_glow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, gradient_glow_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, gradient_glow_pixels, false,
                                                  2, 16) > 0);

  void *inner_glow = flight_create_inner_glow_effect();
  void *inner_glow_effect = flight_upcast_inner_glow_effect(inner_glow);
  const FlightBuiltinGlEffectRunner *inner_glow_runner =
      flight_get_gl_inner_glow_effect_runner();
  CHECK(inner_glow != NULL && inner_glow_effect != NULL && inner_glow_runner != NULL);
  CHECK(flight_set_inner_glow_effect_blur_x(inner_glow, 2.0));
  CHECK(flight_set_inner_glow_effect_blur_y(inner_glow, 2.0));
  CHECK(flight_set_inner_glow_effect_color(inner_glow, 0x00ff00ffu));
  CHECK(flight_set_inner_glow_effect_source_mode(inner_glow, 1));
  flight_register_gl_effect(state, "flight.ffi.InnerGlow", inner_glow_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.InnerGlow", destination, scratch,
                                           inner_glow_effect));
  uint8_t inner_glow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, inner_glow_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, inner_glow_pixels, true, 1,
                                                  32) > 0);

  void *inner_shadow = flight_create_inner_shadow_effect();
  void *inner_shadow_effect = flight_upcast_inner_shadow_effect(inner_shadow);
  const FlightBuiltinGlEffectRunner *inner_shadow_runner =
      flight_get_gl_inner_shadow_effect_runner();
  CHECK(inner_shadow != NULL && inner_shadow_effect != NULL && inner_shadow_runner != NULL);
  CHECK(flight_set_inner_shadow_effect_angle(inner_shadow, 0.0));
  CHECK(flight_set_inner_shadow_effect_blur_x(inner_shadow, 1.0));
  CHECK(flight_set_inner_shadow_effect_blur_y(inner_shadow, 1.0));
  CHECK(flight_set_inner_shadow_effect_color(inner_shadow, 0xff0000ffu));
  CHECK(flight_set_inner_shadow_effect_distance(inner_shadow, 1.0));
  CHECK(flight_set_inner_shadow_effect_source_mode(inner_shadow, 1));
  flight_register_gl_effect(state, "flight.ffi.InnerShadow", inner_shadow_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.InnerShadow", destination, scratch,
                                           inner_shadow_effect));
  uint8_t inner_shadow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, inner_shadow_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, inner_shadow_pixels, true, 0,
                                                  32) > 0);

  void *outer_glow = flight_create_outer_glow_effect();
  void *outer_glow_effect = flight_upcast_outer_glow_effect(outer_glow);
  const FlightBuiltinGlEffectRunner *outer_glow_runner =
      flight_get_gl_outer_glow_effect_runner();
  CHECK(outer_glow != NULL && outer_glow_effect != NULL && outer_glow_runner != NULL);
  CHECK(flight_set_outer_glow_effect_blur_x(outer_glow, 2.0));
  CHECK(flight_set_outer_glow_effect_blur_y(outer_glow, 2.0));
  CHECK(flight_set_outer_glow_effect_color(outer_glow, 0x0000ffffu));
  CHECK(flight_set_outer_glow_effect_source_mode(outer_glow, 1));
  flight_register_gl_effect(state, "flight.ffi.OuterGlow", outer_glow_runner, NULL);
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.OuterGlow", destination, scratch,
                                           outer_glow_effect));
  uint8_t outer_glow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, outer_glow_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, outer_glow_pixels, false, 2,
                                                  32) > 0);

  void *displacement_map_options = flight_create_create_render_texture_options();
  CHECK(displacement_map_options != NULL);
  flight_set_create_render_texture_options_width(displacement_map_options, 4);
  flight_set_create_render_texture_options_height(displacement_map_options, 4);
  void *displacement_map = flight_create_render_texture(displacement_map_options);
  flight_free_create_render_texture_options(displacement_map_options);
  CHECK(displacement_map != NULL);
  CHECK(flight_clear_gl_render_texture(state, displacement_map));
  void *bitmap_displacement = flight_create_bitmap_displacement_effect();
  void *bitmap_displacement_effect =
      flight_upcast_bitmap_displacement_effect(bitmap_displacement);
  const FlightBuiltinGlEffectRunner *bitmap_displacement_runner =
      flight_get_gl_bitmap_displacement_effect_runner();
  const FlightBuiltinGlEffectResolver *bitmap_displacement_resolver =
      flight_get_is_gl_bitmap_displacement_effect_resolvable();
  CHECK(bitmap_displacement != NULL && bitmap_displacement_effect != NULL &&
        bitmap_displacement_runner != NULL && bitmap_displacement_resolver != NULL);
  CHECK(flight_set_bitmap_displacement_effect_map(bitmap_displacement, displacement_map));
  CHECK(flight_set_bitmap_displacement_effect_scale_x(bitmap_displacement, 4.0));
  CHECK(flight_set_bitmap_displacement_effect_scale_y(bitmap_displacement, 0.0));
  CHECK(flight_is_gl_bitmap_displacement_effect_resolvable(state, bitmap_displacement_effect));
  flight_register_gl_effect(state, "flight.ffi.BitmapDisplacement", bitmap_displacement_runner,
                            bitmap_displacement_resolver);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.BitmapDisplacement", destination,
                                           scratch, bitmap_displacement_effect));
  uint8_t bitmap_displacement_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, bitmap_displacement_pixels));
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, bitmap_displacement_pixels, 100) >= 8);

  void *bokeh = flight_create_bokeh_depth_of_field_effect();
  void *bokeh_effect = flight_upcast_bokeh_depth_of_field_effect(bokeh);
  const FlightBuiltinGlEffectRunner *bokeh_runner =
      flight_get_gl_bokeh_depth_of_field_effect_runner();
  CHECK(bokeh != NULL && bokeh_effect != NULL && bokeh_runner != NULL);
  CHECK(flight_set_bokeh_depth_of_field_effect_max_blur(bokeh, 4.0));
  flight_register_gl_effect(state, "flight.ffi.BokehDepthOfField", bokeh_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.BokehDepthOfField", destination,
                                           scratch, bokeh_effect));
  uint8_t bokeh_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, bokeh_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, bokeh_pixels, false, 0, 8) >
        0);
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, bokeh_pixels, 20) > 0);

  void *camera_motion_blur = flight_create_camera_motion_blur_effect();
  void *camera_motion_blur_effect = flight_upcast_camera_motion_blur_effect(camera_motion_blur);
  const FlightBuiltinGlEffectRunner *camera_motion_blur_runner =
      flight_get_gl_camera_motion_blur_effect_runner();
  CHECK(camera_motion_blur != NULL && camera_motion_blur_effect != NULL &&
        camera_motion_blur_runner != NULL);
  CHECK(flight_set_camera_motion_blur_effect_intensity(camera_motion_blur, 1.0f));
  CHECK(flight_set_camera_motion_blur_effect_samples(camera_motion_blur, 16.0f));
  flight_register_gl_effect(state, "flight.ffi.CameraMotionBlur", camera_motion_blur_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.CameraMotionBlur", destination,
                                           scratch, camera_motion_blur_effect));
  uint8_t camera_motion_blur_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, camera_motion_blur_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, camera_motion_blur_pixels,
                                                  false, 0, 16) > 0);

  void *contact_shadows = flight_create_contact_shadows_effect();
  void *contact_shadows_effect = flight_upcast_contact_shadows_effect(contact_shadows);
  const FlightBuiltinGlEffectRunner *contact_shadows_runner =
      flight_get_gl_contact_shadows_effect_runner();
  CHECK(contact_shadows != NULL && contact_shadows_effect != NULL &&
        contact_shadows_runner != NULL);
  CHECK(flight_set_contact_shadows_effect_distance(contact_shadows, 1.0));
  CHECK(flight_set_contact_shadows_effect_opacity(contact_shadows, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.ContactShadows", contact_shadows_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.ContactShadows", destination,
                                           scratch, contact_shadows_effect));
  uint8_t contact_shadow_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, contact_shadow_pixels));
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, contact_shadow_pixels, 40) > 0);

  void *displacement = flight_create_displacement_effect();
  void *displacement_effect = flight_upcast_displacement_effect(displacement);
  const FlightBuiltinGlEffectRunner *displacement_runner =
      flight_get_gl_displacement_effect_runner();
  CHECK(displacement != NULL && displacement_effect != NULL && displacement_runner != NULL);
  CHECK(flight_set_displacement_effect_intensity(displacement, 3.0));
  CHECK(flight_set_displacement_effect_frequency(displacement, 9.0f));
  CHECK(flight_set_displacement_effect_seed(displacement, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Displacement", displacement_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Displacement", destination, scratch,
                                           displacement_effect));
  uint8_t displacement_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, displacement_pixels));
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, displacement_pixels, 80) > 4);

  void *lens_dirt = flight_create_lens_dirt_effect();
  void *lens_dirt_effect = flight_upcast_lens_dirt_effect(lens_dirt);
  const FlightBuiltinGlEffectRunner *lens_dirt_runner =
      flight_get_gl_lens_dirt_effect_runner();
  CHECK(lens_dirt != NULL && lens_dirt_effect != NULL && lens_dirt_runner != NULL);
  CHECK(flight_set_lens_dirt_effect_intensity(lens_dirt, 4.0f));
  CHECK(flight_set_lens_dirt_effect_threshold(lens_dirt, 0.1f));
  CHECK(flight_set_lens_dirt_effect_seed(lens_dirt, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.LensDirt", lens_dirt_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.LensDirt", destination, scratch,
                                           lens_dirt_effect));
  uint8_t lens_dirt_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, lens_dirt_pixels));
  CHECK(gl_effect_brightened_red_pixels(custom_shader_mask, lens_dirt_pixels, 8) > 0);

  void *lens_flare = flight_create_lens_flare_effect();
  void *lens_flare_effect = flight_upcast_lens_flare_effect(lens_flare);
  const FlightBuiltinGlEffectRunner *lens_flare_runner =
      flight_get_gl_lens_flare_effect_runner();
  CHECK(lens_flare != NULL && lens_flare_effect != NULL && lens_flare_runner != NULL);
  CHECK(flight_set_lens_flare_effect_threshold(lens_flare, 0.1f));
  CHECK(flight_set_lens_flare_effect_intensity(lens_flare, 4.0f));
  CHECK(flight_set_lens_flare_effect_ghosts(lens_flare, 8.0f));
  CHECK(flight_set_lens_flare_effect_halo(lens_flare, 0.25f));
  flight_register_gl_effect(state, "flight.ffi.LensFlare", lens_flare_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.LensFlare", destination, scratch,
                                           lens_flare_effect));
  uint8_t lens_flare_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, lens_flare_pixels));
  CHECK(gl_effect_brightened_red_pixels(custom_shader_mask, lens_flare_pixels, 16) > 0);

  void *screen_space_fog = flight_create_screen_space_fog_effect();
  void *screen_space_fog_effect = flight_upcast_screen_space_fog_effect(screen_space_fog);
  const FlightBuiltinGlEffectRunner *screen_space_fog_runner =
      flight_get_gl_screen_space_fog_effect_runner();
  CHECK(screen_space_fog != NULL && screen_space_fog_effect != NULL &&
        screen_space_fog_runner != NULL);
  CHECK(flight_set_screen_space_fog_effect_color(screen_space_fog, 0xff0000ffu));
  CHECK(flight_set_screen_space_fog_effect_density(screen_space_fog, 1.0f));
  flight_register_gl_effect(state, "flight.ffi.ScreenSpaceFog", screen_space_fog_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.ScreenSpaceFog", destination,
                                           scratch, screen_space_fog_effect));
  uint8_t screen_space_fog_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, screen_space_fog_pixels));
  CHECK(gl_effect_channel_range_in_alpha_region(custom_shader_mask, screen_space_fog_pixels, 1) >
        50);

  void *ssao = flight_create_ssao_effect();
  void *ssao_effect = flight_upcast_ssao_effect(ssao);
  const FlightBuiltinGlEffectRunner *ssao_runner = flight_get_gl_ssao_effect_runner();
  CHECK(ssao != NULL && ssao_effect != NULL && ssao_runner != NULL);
  CHECK(flight_set_ssao_effect_radius(ssao, 1.0));
  CHECK(flight_set_ssao_effect_intensity(ssao, 2.0f));
  flight_register_gl_effect(state, "flight.ffi.Ssao", ssao_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Ssao", destination, scratch,
                                           ssao_effect));
  uint8_t ssao_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, ssao_pixels));
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, ssao_pixels, 40) > 0);

  void *backdrop_target = flight_create_gl_velocity_target(state, 8.0, 8.0);
  CHECK(backdrop_target != NULL);
  CHECK(clear_gl_effect_target(backdrop_target, 0.25f, 0.0f, 0.0f, 1.0f));
  void *backdrop_texture = flight_get_gl_texture_render_target_texture(backdrop_target);
  CHECK(backdrop_texture != NULL);
  CHECK(flight_register_gl_blend_effect_backdrop(state, "flight.ffi.runner-backdrop",
                                                  backdrop_texture));

  void *blend = flight_create_blend_effect();
  void *blend_effect = flight_upcast_blend_effect(blend);
  const FlightBuiltinGlEffectRunner *blend_runner = flight_get_gl_blend_effect_runner();
  CHECK(blend != NULL && blend_effect != NULL && blend_runner != NULL);
  CHECK(flight_set_blend_effect_mode(blend, "Difference"));
  CHECK(flight_set_blend_effect_backdrop_key(blend, "flight.ffi.runner-backdrop"));
  CHECK(flight_set_blend_effect_opacity(blend, 1.0f));
  flight_register_gl_effect(state, "flight.ffi.Blend", blend_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Blend", destination, scratch,
                                           blend_effect));
  uint8_t blend_center[4] = {0};
  uint8_t blend_corner[4] = {0};
  CHECK(read_gl_effect_pixel(state, scratch, 4, 4, blend_center));
  CHECK(read_gl_effect_pixel(state, scratch, 0, 0, blend_corner));
  CHECK(blend_center[1] > blend_center[0] + 40 &&
        blend_center[2] > blend_center[0] + 40);
  CHECK(blend_corner[0] > 40 && blend_corner[1] < 10 && blend_corner[2] < 10 &&
        blend_corner[3] > 240);

  void *composite = flight_create_composite_effect();
  void *composite_effect = flight_upcast_composite_effect(composite);
  const FlightBuiltinGlEffectRunner *composite_runner =
      flight_get_gl_composite_effect_runner();
  CHECK(composite != NULL && composite_effect != NULL && composite_runner != NULL);
  CHECK(flight_set_composite_effect_operator(composite, "DestinationIn"));
  CHECK(flight_set_composite_effect_backdrop_key(composite, "flight.ffi.runner-backdrop"));
  flight_register_gl_effect(state, "flight.ffi.Composite", composite_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.Composite", destination, scratch,
                                           composite_effect));
  uint8_t composite_center[4] = {0};
  uint8_t composite_corner[4] = {0};
  CHECK(read_gl_effect_pixel(state, scratch, 4, 4, composite_center));
  CHECK(read_gl_effect_pixel(state, scratch, 0, 0, composite_corner));
  CHECK(composite_center[0] > 40 && composite_center[1] < 10 && composite_center[3] > 240);
  CHECK(composite_corner[3] < 10);

  void *velocity_target = flight_create_gl_velocity_target(state, 8.0, 8.0);
  CHECK(velocity_target != NULL);
  CHECK(clear_gl_effect_target(velocity_target, 4.0f, 0.0f, 0.0f, 1.0f));
  void *velocity_texture = flight_get_gl_texture_render_target_texture(velocity_target);
  CHECK(velocity_texture != NULL);
  void *motion_blur = flight_create_motion_blur_effect();
  void *motion_blur_effect = flight_upcast_motion_blur_effect(motion_blur);
  const FlightBuiltinGlEffectRunner *motion_blur_runner =
      flight_get_gl_motion_blur_effect_runner();
  CHECK(motion_blur != NULL && motion_blur_effect != NULL && motion_blur_runner != NULL);
  CHECK(flight_set_motion_blur_effect_intensity(motion_blur, 1.0f));
  CHECK(flight_set_motion_blur_effect_samples(motion_blur, 16.0f));
  flight_register_gl_effect(state, "flight.ffi.MotionBlur", motion_blur_runner, NULL);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect(state, "flight.ffi.MotionBlur", destination, scratch,
                                           motion_blur_effect));
  uint8_t motion_without_velocity[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, motion_without_velocity));
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, motion_without_velocity, 20) == 0);
  CHECK(clear_gl_effect_target(scratch, 0.0f, 0.0f, 0.0f, 0.0f));
  CHECK(flight_apply_registered_gl_effect_with_attachments(
      state, "flight.ffi.MotionBlur", destination, scratch, motion_blur_effect, NULL,
      velocity_texture));
  uint8_t motion_blur_pixels[8 * 8 * 4] = {0};
  CHECK(read_gl_effect_image(state, scratch, motion_blur_pixels));
  CHECK(gl_effect_colored_pixels_in_alpha_region(custom_shader_mask, motion_blur_pixels, false, 0,
                                                  16) > 0);
  CHECK(gl_effect_changed_red_pixels(custom_shader_mask, motion_blur_pixels, 20) > 0);

  CHECK(!flight_apply_registered_gl_effect(NULL, "flight.ffi.Bloom", source, destination,
                                            bloom_effect));
  CHECK(!flight_apply_registered_gl_effect(state, NULL, source, destination, bloom_effect));
  CHECK(!flight_apply_registered_gl_effect(state, "flight.ffi.Bloom", source, destination,
                                            NULL));

  flight_free_effect_ref(motion_blur_effect);
  flight_free_motion_blur_effect_ref(motion_blur);
  flight_free_effect_ref(composite_effect);
  flight_free_composite_effect_ref(composite);
  flight_free_effect_ref(blend_effect);
  flight_free_blend_effect_ref(blend);
  flight_free_gl_texture_handle(velocity_texture);
  flight_free_gl_texture_handle(backdrop_texture);
  flight_destroy_gl_texture_render_target(velocity_target);
  flight_destroy_gl_texture_render_target(backdrop_target);
  flight_free_gl_texture_render_target(velocity_target);
  flight_free_gl_texture_render_target(backdrop_target);
  flight_free_effect_ref(ssao_effect);
  flight_free_ssao_effect_ref(ssao);
  flight_free_effect_ref(screen_space_fog_effect);
  flight_free_screen_space_fog_effect_ref(screen_space_fog);
  flight_free_effect_ref(lens_flare_effect);
  flight_free_lens_flare_effect_ref(lens_flare);
  flight_free_effect_ref(lens_dirt_effect);
  flight_free_lens_dirt_effect_ref(lens_dirt);
  flight_free_effect_ref(displacement_effect);
  flight_free_displacement_effect_ref(displacement);
  flight_free_effect_ref(contact_shadows_effect);
  flight_free_contact_shadows_effect_ref(contact_shadows);
  flight_free_effect_ref(camera_motion_blur_effect);
  flight_free_camera_motion_blur_effect_ref(camera_motion_blur);
  flight_free_effect_ref(bokeh_effect);
  flight_free_bokeh_depth_of_field_effect_ref(bokeh);
  flight_free_effect_ref(bitmap_displacement_effect);
  flight_free_bitmap_displacement_effect_ref(bitmap_displacement);
  flight_free_texture2_d_ref(displacement_map);
  flight_free_effect_ref(outer_glow_effect);
  flight_free_outer_glow_effect_ref(outer_glow);
  flight_free_effect_ref(inner_shadow_effect);
  flight_free_inner_shadow_effect_ref(inner_shadow);
  flight_free_effect_ref(inner_glow_effect);
  flight_free_inner_glow_effect_ref(inner_glow);
  flight_free_effect_ref(gradient_glow_effect);
  flight_free_gradient_glow_effect_ref(gradient_glow);
  flight_free_effect_ref(gradient_bevel_effect);
  flight_free_gradient_bevel_effect_ref(gradient_bevel);
  flight_free_effect_ref(drop_shadow_effect);
  flight_free_drop_shadow_effect_ref(drop_shadow);
  flight_free_effect_ref(custom_shader_effect);
  flight_free_custom_shader_effect_ref(custom_shader);
  flight_free_effect_ref(bloom_effect);
  flight_free_bloom_effect_ref(bloom);
  flight_free_effect_ref(bevel_effect);
  flight_free_bevel_effect_ref(bevel);
  flight_free_effect_ref(smaa_effect);
  flight_free_smaa_effect_ref(smaa);
  flight_free_effect_ref(fxaa_effect);
  flight_free_fxaa_effect_ref(fxaa);
  flight_free_effect_ref(convolution_effect);
  flight_free_convolution_effect_ref(convolution);
  flight_free_effect_ref(crt_effect);
  flight_free_crt_effect_ref(crt);
  flight_free_effect_ref(halftone_effect);
  flight_free_halftone_effect_ref(halftone);
  flight_free_effect_ref(pixelate_effect);
  flight_free_pixelate_effect_ref(pixelate);
  flight_free_effect_ref(film_grain_effect);
  flight_free_film_grain_effect_ref(film_grain);
  flight_free_effect_ref(glitch_effect);
  flight_free_glitch_effect_ref(glitch);
  flight_free_effect_ref(god_rays_effect);
  flight_free_god_rays_effect_ref(god_rays);
  flight_free_effect_ref(tilt_shift_effect);
  flight_free_tilt_shift_effect_ref(tilt_shift);
  flight_free_effect_ref(radial_blur_effect);
  flight_free_radial_blur_effect_ref(radial_blur);
  flight_free_effect_ref(directional_blur_effect);
  flight_free_directional_blur_effect_ref(directional_blur);
  flight_free_effect_ref(sketch_effect);
  flight_free_sketch_effect_ref(sketch);
  flight_free_effect_ref(kuwahara_effect);
  flight_free_kuwahara_effect_ref(kuwahara);
  flight_free_effect_ref(outline_effect);
  flight_free_outline_effect_ref(outline);
  flight_free_effect_ref(sharpen_effect);
  flight_free_sharpen_effect_ref(sharpen);
  flight_free_effect_ref(median_effect);
  flight_free_median_effect_ref(median);
  flight_free_effect_ref(lens_distortion_effect);
  flight_free_lens_distortion_effect_ref(lens_distortion);
  flight_free_effect_ref(chromatic_aberration_effect);
  flight_free_chromatic_aberration_effect_ref(chromatic_aberration);
  flight_free_effect_ref(scanlines_effect);
  flight_free_scanlines_effect_ref(scanlines);
  flight_free_effect_ref(dither_effect);
  flight_free_dither_effect_ref(dither);
  flight_free_effect_ref(tone_map_effect);
  flight_free_tone_map_effect_ref(tone_map);
  flight_free_effect_ref(white_balance_effect);
  flight_free_white_balance_effect_ref(white_balance);
  flight_free_effect_ref(blur_effect);
  flight_free_blur_effect_ref(blur);
  flight_free_effect_ref(vignette_effect);
  flight_free_vignette_effect_ref(vignette);
  flight_free_effect_ref(posterize_effect);
  flight_free_posterize_effect_ref(posterize);
  flight_destroy_gl_texture_render_target(source);
  flight_destroy_gl_texture_render_target(destination);
  flight_destroy_gl_texture_render_target(scratch);
  flight_free_gl_texture_render_target(source);
  flight_free_gl_texture_render_target(destination);
  flight_free_gl_texture_render_target(scratch);
  return 0;
}

/* Prepares fresh proxies, draws root into target in one pass, and reads the frame back. Fresh
 * proxies per frame make every node newly seen, so each frame resolves its renderers by kind. */
static bool draw_frame(FlightSdlGlHost *host, void *state, void *target, const FlightNode *root,
                       unsigned char *frame) {
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  if (proxies == NULL || !flight_prepare_gl_scene_2d_render(state, proxies, root)) {
    fprintf(stderr, "draw_frame: proxy creation or prepare failed\n");
    flight_free_gl_scene_2d_render_proxies(proxies);
    return false;
  }
  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  if (pass == NULL) {
    fprintf(stderr, "draw_frame: begin pass failed\n");
    flight_free_gl_scene_2d_render_proxies(proxies);
    return false;
  }
  GlStateBracketProbe custom_draw = {host, 0, true, true};
  if (!flight_with_gl_custom_draw(state, visit_raw_gl_scope, &custom_draw) ||
      custom_draw.calls != 1 || custom_draw.registry_reentry_result) {
    fprintf(stderr, "draw_frame: inline GL scope failed\n");
    flight_end_gl_render_pass(state, pass);
    flight_free_gl_render_pass(pass);
    flight_free_gl_scene_2d_render_proxies(proxies);
    return false;
  }
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  bool ended = flight_end_gl_render_pass(state, pass);
  flight_free_gl_render_pass(pass);
  flight_free_gl_scene_2d_render_proxies(proxies);
  if (!ended) {
    fprintf(stderr, "draw_frame: end pass failed\n");
    return false;
  }
  if (!flight_read_sdl_host_gl_pixels(host, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                      (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4)) {
    fprintf(stderr, "draw_frame: readback failed\n");
    return false;
  }
  return true;
}

static int verify_scene_coverage(void *state) {
  void *scene = flight_create_scene2d();
  void *usage = flight_create_scene2d_kind_usage();
  void *catalog = flight_create_empty_scene_coverage_catalog();
  void *entries = flight_vec_scene_coverage_entry_create();
  CHECK(scene != NULL && usage != NULL && catalog != NULL && entries != NULL);
  flight_get_scene2d_kind_usage(usage, scene);

  flight_explain_gl_scene2d_coverage(entries, state, usage, catalog);
  CHECK(flight_vec_scene_coverage_entry_len(entries) == 1);
  void *entry = flight_vec_scene_coverage_entry_get(entries, 0);
  CHECK(entry != NULL && !flight_has_scene_coverage_entry_registrar(entry));

  int64_t registry = flight_render_registry_table("NodeRenderer");
  CHECK(registry >= 0 && registry <= UINT8_MAX);
  char module[] = "@flight-test/gl";
  char registrar[] = "registerTestDisplayObject";
  CHECK(flight_append_scene_coverage_catalog_registration(
      catalog, "DisplayObject", (uint8_t)registry, module, registrar));
  module[0] = '!';
  registrar[0] = '!';
  flight_explain_gl_scene2d_coverage(entries, state, usage, catalog);
  CHECK(flight_vec_scene_coverage_entry_len(entries) == 1);
  entry = flight_vec_scene_coverage_entry_get(entries, 0);
  CHECK(entry != NULL);
  char *reported_module = flight_get_scene_coverage_entry_module(entry);
  char *reported_registrar = flight_get_scene_coverage_entry_registrar(entry);
  CHECK(reported_module != NULL && strcmp(reported_module, "@flight-test/gl") == 0);
  CHECK(reported_registrar != NULL && strcmp(reported_registrar, "registerTestDisplayObject") == 0);
  flight_free_string(reported_module);
  flight_free_string(reported_registrar);

  flight_vec_scene_coverage_entry_free(entries);
  flight_free_scene_coverage_catalog(catalog);
  flight_free_scene2_dkind_usage(usage);
  flight_free_scene2_d_ref(scene);
  return 0;
}

static int verify_vector_clip_without_stencil(FlightSdlGlHost *host, void *state, FlightNode *root,
                                               FlightNode *red, unsigned char *frame) {
  void *target = flight_create_gl_velocity_target(state, SCENE_WIDTH, SCENE_HEIGHT);
  void *proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *clip = flight_create_clip_region_from_circle(8.0, 7.0, 5.0, 0.1);
  CHECK(target != NULL && proxies != NULL && clip != NULL);
  CHECK(flight_set_node2d_clip(red, clip));
  flight_free_clip_region_ref(clip);
  flight_enable_gl_clip_support(state);
  CHECK(flight_prepare_gl_scene_2d_render(state, proxies, root));

  void *pass = flight_begin_gl_render_pass(state, target, NULL);
  CHECK(pass != NULL);
  char *problem = flight_explain_gl_vector_clip(state);
  CHECK(problem != NULL && strcmp(problem, "GL vector clipping requires a stencil attachment") == 0);
  flight_free_string(problem);
  flight_render_gl_scene2d(state, proxies, pass, root, NULL);
  CHECK(flight_end_gl_render_pass(state, pass));
  flight_free_gl_render_pass(pass);
  CHECK(flight_read_gl_render_target_pixels(state, target, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                            (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 12, 9, UINT32_C(0xffffffff)));
  CHECK(pixel_matches(frame, 32, 18, UINT32_C(0x00ff00ff)));

  CHECK(flight_set_node2d_clip(red, NULL));
  flight_free_gl_scene_2d_render_proxies(proxies);
  flight_destroy_gl_texture_render_target(target);
  flight_free_gl_texture_render_target(target);
  return 0;
}

static int verify_gl_velocity_dispatch(void *state, FlightNode *root, unsigned char *frame) {
  void *field = flight_create_velocity_field();
  void *target = flight_create_gl_velocity_target(state, SCENE_WIDTH, SCENE_HEIGHT);
  FlightGlVelocityWriter *writer = flight_gl_node2d_velocity_writer();
  char *kind = flight_get_node_kind(root);
  CHECK(field != NULL && target != NULL && writer != NULL && kind != NULL);

  flight_contribute_transform_velocity(field, root);
  CHECK(flight_set_node2d_x(root, 2.0));
  flight_invalidate_node_local_transform(root);
  flight_begin_velocity_frame(field);
  flight_contribute_transform_velocity(field, root);

  flight_render_gl_velocity(state, root, field, target);
  CHECK(flight_read_gl_render_target_pixels(state, target, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                            (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 12, 9, UINT32_C(0x00000000)));

  flight_register_gl_velocity_writer(state, kind, writer);
  flight_free_gl_velocity_writer(writer);
  flight_free_string(kind);
  flight_render_gl_velocity(state, root, field, target);
  CHECK(flight_read_gl_render_target_pixels(state, target, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                            (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 12, 9, UINT32_C(0xff0000ff)));

  FlightNode *emitter = flight_create_particle_emitter_2d();
  void *atlas = flight_create_texture_atlas();
  FlightGlVelocityWriter *particle_writer = flight_gl_particle_emitter2d_velocity_writer();
  char *particle_kind = flight_get_node_kind(emitter);
  CHECK(emitter != NULL && atlas != NULL && particle_writer != NULL && particle_kind != NULL);
  flight_add_texture_atlas_region(atlas, 0.0f, 0.0f, 8.0f, 8.0f, 0.0f, 0.0f, "particle");
  CHECK(flight_set_particle_emitter2_d_atlas(emitter, atlas));
  size_t horizontal_particle =
      flight_append_particle_emitter_2d_particle(emitter, 0, 20.0f, 8.0f, 0.0f, 1.0f);
  size_t vertical_particle =
      flight_append_particle_emitter_2d_particle(emitter, 0, 36.0f, 18.0f, 0.0f, 1.0f);
  flight_set_particle_emitter_2d_particle_velocity(emitter, horizontal_particle, 1.0f, 0.0f);
  flight_set_particle_emitter_2d_particle_velocity(emitter, vertical_particle, 0.0f, 1.0f);

  flight_render_gl_velocity(state, emitter, field, target);
  CHECK(flight_read_gl_render_target_pixels(state, target, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                            (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 22, 10, UINT32_C(0x00000000)));
  CHECK(pixel_matches(frame, 38, 20, UINT32_C(0x00000000)));

  flight_register_gl_velocity_writer(state, particle_kind, particle_writer);
  flight_free_gl_velocity_writer(particle_writer);
  flight_free_string(particle_kind);
  flight_render_gl_velocity(state, emitter, field, target);
  CHECK(flight_read_gl_render_target_pixels(state, target, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                            (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 22, 10, UINT32_C(0xff0000ff)));
  CHECK(pixel_matches(frame, 38, 20, UINT32_C(0x00ff00ff)));

  flight_free_texture_atlas_ref(atlas);
  flight_free_node(emitter);
  flight_destroy_gl_texture_render_target(target);
  flight_free_gl_texture_render_target(target);
  flight_free_velocity_field(field);
  return 0;
}

static int verify_gl_forward_lights(void *state) {
  void *layout = flight_canonical_mesh_geometry_layout();
  void *geometry_options = flight_create_mesh_geometry_options(NULL, 0, layout);
  void *geometry_value = flight_create_mesh_geometry(geometry_options);
  void *geometry = flight_create_mesh_geometry_ref(geometry_value);
  void *materials = flight_create_mesh_materials();
  FlightNode *mesh = flight_create_mesh(geometry, materials);
  FlightNode *scene = flight_create_node3d("flight.ffi.GlForwardLightScene");
  void *camera = flight_create_camera_3d();
  void *eye = flight_create_vector3(0.0, 0.0, 10.0);
  void *center = flight_create_vector3(0.0, 0.0, 0.0);
  void *up = flight_create_vector3(0.0, 1.0, 0.0);
  void *lights = flight_create_scene_3d_lights();
  void *point = flight_create_point_light();
  CHECK(layout != NULL && geometry_options != NULL && geometry != NULL && materials != NULL &&
        mesh != NULL && scene != NULL && camera != NULL && eye != NULL && center != NULL &&
        up != NULL && lights != NULL && point != NULL);

  flight_free_vertex_attribute_layout_ref(layout);
  flight_free_node(flight_add_node_child(scene, mesh));
  flight_free_mesh_geometry_ref(geometry);
  flight_free_mesh_materials(materials);
  flight_set_camera3_d_near(camera, 0.1);
  flight_set_camera3_d_far(camera, 100.0);
  flight_set_camera_3d_aspect(camera, 1.0);
  flight_set_camera_3d_view_matrix4_from_look_at(camera, eye, center, up);
  flight_free_vector3(up);
  flight_free_vector3(center);
  flight_free_vector3(eye);
  flight_set_point_light_range(point, -1.0);
  CHECK(flight_append_scene3_dlights_point_light(lights, point));
  flight_free_point_light(point);

  void *render_list = flight_prepare_gl_scene_3d_render(state, scene, camera, lights, 1.0);
  void *forward = flight_create_gl_scene_3d_forward_light_list();
  CHECK(render_list != NULL && forward != NULL);
  CHECK(flight_get_scene3_drender_list_mesh_count(render_list) == 1);
  flight_prepare_gl_scene3d_forward_lights(forward, state, render_list, lights);
  CHECK(flight_get_gl_scene3_dforward_light_list_mesh_count(forward) == 1);
  CHECK(flight_get_gl_scene3_dforward_light_list_mesh_point_count(forward, 0) == 1);
  CHECK(flight_get_gl_scene3_dforward_light_list_mesh_point_count(forward, 1) == 0);

  flight_free_gl_scene3_dforward_light_list(forward);
  flight_free_scene3_drender_list(render_list);
  flight_free_scene3_dlights(lights);
  flight_free_camera3_d(camera);
  flight_free_node(scene);
  flight_free_node(mesh);
  return 0;
}

int main(void) {
  void *geometry = flight_create_quad_mesh_geometry(1.0, 1.0);
  CHECK(geometry != NULL);
  const uint32_t uv0[] = {0};
  const uint32_t uv0_and_uv1[] = {0, 1};
  void *served = flight_explain_gl_mesh_geometry_uv_sets(geometry, uv0, 1);
  void *unserved = flight_explain_gl_mesh_geometry_uv_sets(geometry, uv0_and_uv1, 2);
  CHECK(served != NULL && unserved != NULL);
  CHECK(!flight_get_mesh_geometry_uv_set_explanation_samples_at_origin(served));
  CHECK(flight_get_mesh_geometry_uv_set_explanation_samples_at_origin(unserved));
  flight_free_mesh_geometry_uv_set_explanation(served);
  flight_free_mesh_geometry_uv_set_explanation(unserved);
  flight_free_mesh_geometry(geometry);

  void *options = flight_create_sdl_host_options("flight-ffi sdl gl render", SCENE_WIDTH,
                                                 SCENE_HEIGHT, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    printf("flight-ffi sdl gl render: skipped (%s)\n", reason == NULL ? "no reason" : reason);
    flight_free_string(reason);
    return 0;
  }
  CHECK(flight_make_sdl_host_gl_context_current(host));

  /* The GL capability is a host-owned token. It unlocks the generic surface lifecycle and the
   * window render-context subscription without exposing or copying the native SDL handle. */
  void *gl_capability = flight_get_sdl_host_gl_capability(host);
  void *app_window = flight_create_app_window();
  void *host_surface = flight_create_sdl_host_surface(host);
  CHECK(gl_capability != NULL && app_window != NULL && host_surface != NULL);
  flight_attach_window_render_context(gl_capability, app_window, host_surface);
  void *gl_surface = flight_create_gl_surface(gl_capability, app_window, SCENE_WIDTH, SCENE_HEIGHT,
                                              NULL);
  CHECK(gl_surface != NULL);
  flight_destroy_gl_surface(gl_capability, gl_surface);
  flight_free_gl_surface_ref(gl_surface);
  gl_surface = flight_create_gl_surface_from_native_handle(gl_capability, host_surface, NULL);
  CHECK(gl_surface != NULL);
  flight_destroy_gl_surface(gl_capability, gl_surface);
  flight_free_gl_surface_ref(gl_surface);
  flight_detach_window_render_context(app_window);

  /* The infrastructure binds no node renderer, so every kind below draws only once bound. */
  void *state_options = flight_gl_render_infrastructure();
  CHECK(state_options != NULL);
#if defined(FLIGHT_HOST_IMAGE_WGPU)
  FlightWgpuImageHost *image_host = flight_create_wgpu_image_host();
  void *image_capability = flight_get_wgpu_image_host_capability(image_host);
  void *canvas_capability = flight_get_sdl_host_canvas_capability(host);
  CHECK(image_host != NULL && image_capability != NULL && canvas_capability != NULL);
  CHECK(flight_set_gl_render_state_options_hosts(state_options, canvas_capability, image_capability));
#endif
  void *state = flight_create_gl_render_state(host, state_options);
  flight_free_gl_render_state_options(state_options);
  CHECK(state != NULL);
  CHECK(verify_scene_coverage(state) == 0);
  CHECK(verify_gl_effect_runner_dispatch(state) == 0);

  GlStateBracketProbe bracket_probe = {host, 0, true, true};
  CHECK(!flight_with_gl_custom_draw(state, visit_raw_gl_scope, &bracket_probe));
  CHECK(bracket_probe.calls == 0);
  CHECK(flight_with_gl_render_state(state, visit_raw_gl_scope, &bracket_probe));
  CHECK(bracket_probe.calls == 1);
  CHECK(!bracket_probe.registry_reentry_result);
  bracket_probe.callback_result = false;
  CHECK(!flight_with_gl_render_state(state, visit_raw_gl_scope, &bracket_probe));
  CHECK(bracket_probe.calls == 2);
  CHECK(!bracket_probe.registry_reentry_result);
  CHECK(!flight_with_gl_render_state(state, NULL, &bracket_probe));
  CHECK(bracket_probe.calls == 2);
  CHECK(flight_make_sdl_host_gl_context_current(host));

  /* The pool bracket owns every lease but transfers an owned list of shared Texture2D handles to
   * its callback. Generic texture inspection remains available; every GL registry route is
   * refused until the callback returns, including pool/host teardown and nested brackets. */
  void *lease_descriptor = flight_create_render_target_descriptor();
  void *lease_descriptors = flight_create_gl_render_texture_descriptor_list();
  void *lease_pool = flight_create_gl_render_texture_pool(host);
  CHECK(lease_descriptor != NULL && lease_descriptors != NULL && lease_pool != NULL);
  flight_set_render_target_descriptor_width(lease_descriptor, 6.0);
  flight_set_render_target_descriptor_height(lease_descriptor, 4.0);
  CHECK(flight_append_gl_render_texture_descriptor_list(lease_descriptors, lease_descriptor));
  CHECK(flight_append_gl_render_texture_descriptor_list(lease_descriptors, lease_descriptor));
  GlRenderTextureLeaseProbe lease_probe = {host,  state, lease_pool, lease_descriptors, NULL, 0,
                                           false, false, false,    false,             false};
  CHECK(!flight_with_gl_render_textures(state, lease_pool, lease_descriptors,
                                        inspect_gl_render_texture_leases, &lease_probe));
  CHECK(lease_probe.calls == 1 && lease_probe.retained_texture != NULL);
  CHECK(lease_probe.state_refused && lease_probe.pool_refused && lease_probe.nested_refused &&
        lease_probe.item_dimensions_match);
  CHECK(!flight_release_gl_render_texture(state, lease_pool, lease_probe.retained_texture));
  flight_free_texture2_d_ref(lease_probe.retained_texture);
  lease_probe.retained_texture = NULL;
  lease_probe.callback_result = true;
  CHECK(flight_with_gl_render_textures(state, lease_pool, lease_descriptors,
                                       inspect_gl_render_texture_leases, &lease_probe));
  CHECK(lease_probe.calls == 2 && lease_probe.retained_texture != NULL);
  CHECK(!flight_release_gl_render_texture(state, lease_pool, lease_probe.retained_texture));
  flight_free_texture2_d_ref(lease_probe.retained_texture);
  CHECK(!flight_with_gl_render_textures(state, lease_pool, lease_descriptors, NULL, &lease_probe));
  CHECK(lease_probe.calls == 2);
  CHECK(flight_destroy_gl_render_texture_pool(state, lease_pool));
  flight_free_gl_render_texture_pool(lease_pool);
  flight_free_gl_render_texture_descriptor_list(lease_descriptors);
  flight_free_render_target_descriptor(lease_descriptor);

  /* The value constructor and backend pools share the canonical owned Ref<Texture2D> family. */
  void *render_texture_options = flight_create_create_render_texture_options();
  CHECK(render_texture_options != NULL);
  flight_set_create_render_texture_options_width(render_texture_options, 4);
  flight_set_create_render_texture_options_height(render_texture_options, 4);
  void *render_texture = flight_create_render_texture(render_texture_options);
  flight_free_create_render_texture_options(render_texture_options);
  CHECK(render_texture != NULL);
  CHECK(flight_clear_gl_render_texture(state, render_texture));
  flight_destroy_gl_render_texture__texture2_d(state, render_texture);
  flight_free_texture2_d_ref(render_texture);

  /* The three target-to-target effect entries share the same pool-owned Texture2D handles. The
   * generated lock group refuses every mutable alias before GL sees it, then the distinct calls
   * run their real two-pass and registered-chain recipes. */
  void *effect_texture_descriptor = flight_create_render_target_descriptor();
  void *effect_texture_pool = flight_create_gl_render_texture_pool(host);
  CHECK(effect_texture_descriptor != NULL && effect_texture_pool != NULL);
  flight_set_render_target_descriptor_width(effect_texture_descriptor, 8.0);
  flight_set_render_target_descriptor_height(effect_texture_descriptor, 8.0);
  void *effect_source =
      flight_acquire_gl_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  void *effect_dest =
      flight_acquire_gl_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  void *effect_scratch =
      flight_acquire_gl_render_texture(state, effect_texture_pool, effect_texture_descriptor);
  flight_free_render_target_descriptor(effect_texture_descriptor);
  CHECK(effect_source != NULL && effect_dest != NULL && effect_scratch != NULL);
  CHECK(flight_clear_gl_render_texture(state, effect_source));
  CHECK(flight_clear_gl_render_texture(state, effect_dest));
  CHECK(flight_clear_gl_render_texture(state, effect_scratch));

  void *blur = flight_create_blur_effect();
  CHECK(blur != NULL);
  CHECK(flight_set_blur_effect_blur_x(blur, 1.0));
  CHECK(flight_set_blur_effect_blur_y(blur, 1.0));
  void *blur_effect = flight_upcast_blur_effect(blur);
  void *gaussian = flight_create_gl_gaussian_blur_options();
  CHECK(blur_effect != NULL && gaussian != NULL);
  CHECK(flight_set_gl_gaussian_blur_options_blur_x(gaussian, 1.0f));
  CHECK(flight_set_gl_gaussian_blur_options_blur_y(gaussian, 1.0f));
  const void *effects[] = {blur_effect};
  flight_register_gl_blur_effect(state);

  CHECK(flight_apply_blur_effect_to_gl_render_textures(state, effect_source, effect_dest,
                                                        effect_dest, blur) == -1);
  CHECK(flight_apply_gaussian_blur_to_gl_render_textures(state, effect_source, effect_dest,
                                                          effect_dest, gaussian) == -1);
  CHECK(flight_apply_gl_effects_to_render_texture(state, effect_texture_pool, effect_source,
                                                   effect_dest, effect_dest, effects, 1) == -1);
  CHECK(flight_apply_blur_effect_to_gl_render_textures(state, effect_source, effect_dest,
                                                        effect_scratch, blur) == 1);
  CHECK(flight_clear_gl_render_texture(state, effect_dest));
  CHECK(flight_clear_gl_render_texture(state, effect_scratch));
  CHECK(flight_apply_gaussian_blur_to_gl_render_textures(state, effect_source, effect_dest,
                                                          effect_scratch, gaussian) == 1);
  CHECK(flight_clear_gl_render_texture(state, effect_dest));
  CHECK(flight_clear_gl_render_texture(state, effect_scratch));
  CHECK(flight_apply_gl_effects_to_render_texture(state, effect_texture_pool, effect_source,
                                                   effect_dest, effect_scratch, effects, 1) == 1);

  void *chain_shader = flight_create_custom_shader_effect();
  void *chain_effect = flight_upcast_custom_shader_effect(chain_shader);
  CHECK(chain_effect != NULL && flight_set_custom_shader_effect_shader_key(chain_shader, "chain"));
  flight_register_gl_custom_shader_effect(state);
  flight_register_gl_custom_shader_source(
      state, "chain", "#version 300 es\nprecision highp float; in vec2 v_texCoord;"
      "uniform sampler2D original; uniform sampler2D early; out vec4 o_color;"
      "void main(){o_color=mix(texture(original,v_texCoord),texture(early,v_texCoord),0.5);}");
  flight_set_effect_step_name(blur_effect, "first");
  flight_set_custom_shader_effect_chain_input(chain_shader, "original", "");
  flight_set_custom_shader_effect_chain_input(chain_shader, "early", "first");
  const void *chain[] = {blur_effect, chain_effect};
  CHECK(flight_apply_gl_effects_to_render_texture(state, effect_texture_pool, effect_source,
                                                 effect_dest, effect_scratch, chain, 2) == 1);
  flight_free_effect_ref(chain_effect);
  flight_free_custom_shader_effect_ref(chain_shader);
  CHECK(flight_destroy_gl_render_texture_pool(state, effect_texture_pool));
  flight_free_gl_render_texture_pool(effect_texture_pool);
  flight_free_texture2_d_ref(effect_source);
  flight_free_texture2_d_ref(effect_dest);
  flight_free_texture2_d_ref(effect_scratch);
  flight_free_gl_gaussian_blur_options(gaussian);
  flight_free_effect_ref(blur_effect);
  flight_free_blur_effect_ref(blur);

  /* Built-in effect runners cross only as SDK-owned borrowed handles. The kind-taking registrar
   * copies the selected function value into the state, so releasing an owned lookup copy does not
   * unregister it or affect the borrowed handle. */
  const FlightBuiltinGlEffectRunner *blur_runner = flight_get_gl_blur_effect_runner();
  CHECK(blur_runner != NULL && blur_runner == flight_get_gl_blur_effect_runner());
  CHECK(!flight_has_gl_effect_runner(state, "flight.ffi.BorrowedBlurEffect"));
  flight_register_gl_effect(state, "flight.ffi.BorrowedBlurEffect", blur_runner, NULL);
  CHECK(flight_has_gl_effect_runner(state, "flight.ffi.BorrowedBlurEffect"));
  FlightGlEffectRunner *owned_blur_runner =
      flight_get_gl_effect_runner(state, "flight.ffi.BorrowedBlurEffect");
  CHECK(owned_blur_runner != NULL);
  flight_free_gl_effect_runner(owned_blur_runner);
  CHECK(flight_has_gl_effect_runner(state, "flight.ffi.BorrowedBlurEffect"));
  flight_register_gl_effect(state, "flight.ffi.RefusedEffect", NULL, NULL);
  CHECK(!flight_has_gl_effect_runner(state, "flight.ffi.RefusedEffect"));
  const FlightBuiltinGlEffectRunner *forged_runner =
      (const FlightBuiltinGlEffectRunner *)(uintptr_t)0x12345u;
  flight_register_gl_effect(state, "flight.ffi.ForgedEffect", forged_runner, NULL);
  CHECK(!flight_has_gl_effect_runner(state, "flight.ffi.ForgedEffect"));

  flight_register_gl_standard_material(state);
  flight_register_standard_gl_texture_resolvers(state);

  /* Native GL names cross only as host-bound tokens tied to the state or target that owns them. */
  void *native_render_texture_options = flight_create_create_render_texture_options();
  CHECK(native_render_texture_options != NULL);
  flight_set_create_render_texture_options_width(native_render_texture_options, 4);
  flight_set_create_render_texture_options_height(native_render_texture_options, 4);
  void *native_render_texture = flight_create_render_texture(native_render_texture_options);
  flight_free_create_render_texture_options(native_render_texture_options);
  CHECK(native_render_texture != NULL);
  CHECK(flight_clear_gl_render_texture(state, native_render_texture));

  /* The open Effect argument is the existing owned EffectRef carrier. A real host-bound texture
   * resolver refuses an absent map, accepts the live render texture, and follows clearing it. */
  void *bitmap_displacement = flight_create_bitmap_displacement_effect();
  void *bitmap_displacement_effect =
      flight_upcast_bitmap_displacement_effect(bitmap_displacement);
  CHECK(bitmap_displacement != NULL && bitmap_displacement_effect != NULL);
  flight_register_gl_bitmap_displacement_effect(state);
  CHECK(!flight_is_gl_bitmap_displacement_effect_resolvable(state, NULL));
  CHECK(!flight_is_gl_effect_resolvable(state, NULL));
  CHECK(!flight_is_gl_bitmap_displacement_effect_resolvable(state,
                                                              bitmap_displacement_effect));
  CHECK(!flight_is_gl_effect_resolvable(state, bitmap_displacement_effect));
  CHECK(flight_set_bitmap_displacement_effect_map(bitmap_displacement,
                                                   native_render_texture));
  CHECK(flight_is_gl_bitmap_displacement_effect_resolvable(state,
                                                             bitmap_displacement_effect));
  CHECK(flight_is_gl_effect_resolvable(state, bitmap_displacement_effect));
  CHECK(flight_set_bitmap_displacement_effect_map(bitmap_displacement, NULL));
  CHECK(!flight_is_gl_bitmap_displacement_effect_resolvable(state,
                                                              bitmap_displacement_effect));
  CHECK(!flight_is_gl_effect_resolvable(state, bitmap_displacement_effect));
  flight_free_effect_ref(bitmap_displacement_effect);
  flight_free_bitmap_displacement_effect_ref(bitmap_displacement);

  /* The custom-shader resolver is state-local as well: the effect is refused until the exact key
   * has source on this state, then both the specialized and registry queries accept it. */
  void *custom_shader = flight_create_custom_shader_effect();
  void *custom_shader_effect = flight_upcast_custom_shader_effect(custom_shader);
  CHECK(custom_shader != NULL && custom_shader_effect != NULL);
  void *custom_shader_bitmap_value = flight_create_bitmap(1u, 1u, 0xffffffff);
  void *custom_shader_bitmap = flight_share_bitmap(custom_shader_bitmap_value);
  flight_free_bitmap_ref(custom_shader_bitmap_value);
  CHECK(custom_shader_bitmap != NULL);
  flight_set_custom_shader_effect_bitmap_input(custom_shader, "u_mask",
                                               custom_shader_bitmap);
  flight_free_bitmap_ref(custom_shader_bitmap);
  CHECK(flight_set_custom_shader_effect_shader_key(custom_shader, "flight.ffi.resolvable"));
  flight_register_gl_custom_shader_effect(state);
  CHECK(!flight_is_gl_custom_shader_effect_resolvable(state, custom_shader_effect));
  CHECK(!flight_is_gl_effect_resolvable(state, custom_shader_effect));
  flight_register_gl_custom_shader_source(
      state, "flight.ffi.resolvable",
      "#version 330 core\nout vec4 color; void main() { color = vec4(1.0); }");
  CHECK(flight_is_gl_custom_shader_effect_resolvable(state, custom_shader_effect));
  CHECK(flight_is_gl_effect_resolvable(state, custom_shader_effect));
  flight_free_effect_ref(custom_shader_effect);
  flight_free_custom_shader_effect_ref(custom_shader);

  void *canonical_render_texture =
      flight_texture2_d_ref_into_texture_ref(native_render_texture);
  CHECK(canonical_render_texture != NULL);
  void *native_texture = flight_resolve_gl_texture(state, canonical_render_texture, -1, -1);
  CHECK(native_texture != NULL);

  void *external_options = flight_create_create_external_texture_options();
  CHECK(external_options != NULL);
  flight_set_create_external_texture_options_width(external_options, 4);
  flight_set_create_external_texture_options_height(external_options, 4);
  void *external_texture =
      flight_create_external_gl_texture(state, native_texture, external_options);
  flight_free_create_external_texture_options(external_options);
  CHECK(external_texture != NULL);
  CHECK(flight_dispose_external_gl_texture(state, external_texture));
  flight_free_texture2_d_ref(external_texture);

  void *effect_state = flight_create_gl_effect_state(state, NULL);
  CHECK(effect_state != NULL);
  CHECK(flight_register_gl_blend_effect_backdrop(state, "flight.ffi.native", native_texture));
  CHECK(flight_set_gl_effect_velocity_texture(effect_state, native_texture));
  CHECK(flight_set_gl_effect_velocity_texture(effect_state, NULL));
  void *stale_native_texture = native_texture;
  flight_free_gl_texture_handle(native_texture);
  flight_free_gl_texture_handle(native_texture);
  CHECK(!flight_set_gl_effect_velocity_texture(effect_state, stale_native_texture));
  flight_free_texture_ref(canonical_render_texture);

  void *target = flight_create_gl_screen_render_target(host, SCENE_WIDTH, SCENE_HEIGHT);
  CHECK(target != NULL);
  CHECK(flight_create_gl_cube_render_target(NULL, 4.0f, NULL) == NULL);
  CHECK(flight_create_gl_cube_render_target(state, 0.0f, NULL) == NULL);
  void *cube = flight_create_gl_cube_render_target(state, 4.0f, NULL);
  CHECK(cube != NULL);
  void *host_owned_cube = flight_create_gl_cube_render_target(state, 4.0f, NULL);
  CHECK(host_owned_cube != NULL && host_owned_cube != cube);

  FlightNode *root = flight_create_display_object();
  FlightNode *shapes = flight_create_scene2d_from_svg_document(SCENE_SVG, NULL, NULL);
  CHECK(root != NULL && shapes != NULL);
  CHECK(flight_get_node_child_count(shapes) == 3);
  CHECK(flight_set_node2d_x(shapes, SCENE_OFFSET_X));
  CHECK(flight_set_node2d_y(shapes, SCENE_OFFSET_Y));
  FlightNode *background = flight_get_node_child_at(shapes, 0);
  FlightNode *red = flight_get_node_child_at(shapes, 1);
  FlightNode *green = flight_get_node_child_at(shapes, 2);
  CHECK(background != NULL && red != NULL && green != NULL);
  CHECK(flight_set_node_kind(red, CUSTOM_KIND));
  CHECK(flight_set_node_kind(green, CUSTOM_KIND));
  flight_free_node(flight_add_node_child(root, shapes));

  const FlightBuiltinGlNodeRenderer *scene_renderer = flight_get_gl_scene2d_renderer();
  const FlightBuiltinGlNodeRenderer *shape_renderer = flight_get_gl_shape_renderer();
  CHECK(scene_renderer != NULL && shape_renderer != NULL && scene_renderer != shape_renderer);
  char *root_kind = flight_get_node_kind(root);
  char *container_kind = flight_get_node_kind(shapes);
  char *background_kind = flight_get_node_kind(background);
  CHECK(root_kind != NULL && container_kind != NULL && background_kind != NULL);
  flight_register_gl_node_renderer(state, root_kind, scene_renderer);
  flight_register_gl_node_renderer(state, container_kind, scene_renderer);
  flight_register_gl_node_renderer(state, background_kind, shape_renderer);
  /* Refused registrations leave the state unchanged. */
  flight_register_gl_node_renderer(NULL, CUSTOM_KIND, shape_renderer);
  flight_register_gl_node_renderer(state, NULL, shape_renderer);
  flight_register_gl_node_renderer(state, CUSTOM_KIND, NULL);
  flight_free_string(root_kind);
  flight_free_string(container_kind);
  flight_free_string(background_kind);

  unsigned char *frame = malloc((size_t)SCENE_WIDTH * SCENE_HEIGHT * 4);
  CHECK(frame != NULL);

  void *blue_clear = flight_create_render_target_clear_color(0.0f, 0.0f, 1.0f, 1.0f);
  CHECK(blue_clear != NULL);
  CHECK(!flight_clear_gl_render_target(target, NULL));
  CHECK(!flight_clear_gl_render_target(NULL, blue_clear));
  CHECK(flight_clear_gl_render_target(target, blue_clear));
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                      (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 0, 0, UINT32_C(0x0000ffff)));

  CHECK(!flight_append_render_target_clear_attachment_color(NULL, true, 0.0f, 0.0f, 0.0f, 1.0f));
  CHECK(flight_append_render_target_clear_attachment_color(blue_clear, true, 0.0f, 0.0f, 0.0f,
                                                          1.0f));
  CHECK(flight_clear_gl_render_target_attachments(target, blue_clear));
  flight_free_render_target_clear(blue_clear);
  CHECK(flight_read_sdl_host_gl_pixels(host, 0, 0, SCENE_WIDTH, SCENE_HEIGHT, frame,
                                      (size_t)SCENE_WIDTH * SCENE_HEIGHT * 4));
  CHECK(pixel_matches(frame, 0, 0, UINT32_C(0x000000ff)));

  CHECK(draw_frame(host, state, target, root, frame));
  for (size_t index = 0; index < sizeof PROBES / sizeof PROBES[0]; ++index) {
    CHECK(pixel_matches(frame, PROBES[index].x, PROBES[index].y, PROBES[index].first_frame));
  }
  /* Redraw the same probes through a padded original-source effect cache. */
  void *cache_options = flight_gl_scene2d_render_preset();
  void *cache_state = flight_create_gl_render_state(host, cache_options);
  flight_free_gl_render_state_options(cache_options);
  void *cache_proxies = flight_create_gl_scene_2d_render_proxies(host);
  void *cache_pool = flight_create_gl_render_texture_pool(host);
  CHECK(cache_state != NULL && cache_proxies != NULL && cache_pool != NULL);
  flight_enable_gl_render_cache(state);
  void *identity = flight_create_custom_shader_effect();
  void *identity_effect = flight_upcast_custom_shader_effect(identity);
  CHECK(identity_effect != NULL && flight_set_custom_shader_effect_shader_key(identity, "cache"));
  flight_register_gl_custom_shader_source(
      state, "cache", "#version 300 es\nprecision highp float; in vec2 v_texCoord;"
      "uniform sampler2D original; out vec4 o_color;"
      "void main(){o_color=texture(original,v_texCoord);}");
  flight_set_custom_shader_effect_chain_input(identity, "original", "");
  const void *cache_effects[] = {identity_effect};
  void *padding = flight_create_render_cache_refresh_options();
  CHECK(padding != NULL && flight_set_render_cache_refresh_options_padding(padding, 3.0));
  void *baked = flight_bake_gl_effect_cache(state, cache_state, cache_proxies, cache_pool,
                                             root, cache_effects, 1, padding);
  CHECK(baked != NULL);
  flight_free_render_cache_refresh_options(padding);
  void *snapshot = flight_create_shared_render_cache(baked);
  void *adapter = flight_use_gl_render_cache(state, root, snapshot);
  CHECK(adapter != NULL);
  flight_free_gl_render_state_render_proxy_adapter_ref(adapter);
  CHECK(draw_frame(host, state, target, root, frame));
  for (size_t index = 0; index < sizeof PROBES / sizeof PROBES[0]; ++index) {
    CHECK(pixel_matches(frame, PROBES[index].x, PROBES[index].y, PROBES[index].first_frame));
  }
  flight_invalidate_gl_effect_cache(state, root, snapshot);
  flight_free_render_cache_ref(snapshot);
  flight_free_effect_ref(identity_effect);
  flight_free_custom_shader_effect_ref(identity);
  CHECK(flight_destroy_gl_render_texture_pool(state, cache_pool));
  flight_free_gl_render_texture_pool(cache_pool);
  flight_destroy_gl_render_state(cache_state, cache_proxies);
  flight_free_gl_scene_2d_render_proxies(cache_proxies);
  flight_free_gl_render_state(cache_state);
  CHECK(verify_gl_compressed_texture_upload(host, state, target, root) == 0);

  flight_register_gl_node_renderer(state, CUSTOM_KIND, shape_renderer);

  /* The render-texture callback receives a scoped pass token. Drawing through its exact state and
   * pass pair succeeds, while state-only lookup and caller-driven end are refused. The token is
   * stale on return and a NULL callback never opens the SDK bracket. */
  void *callback_descriptor = flight_create_render_target_descriptor();
  void *callback_pool = flight_create_gl_render_texture_pool(host);
  void *callback_proxies = flight_create_gl_scene_2d_render_proxies(host);
  CHECK(callback_descriptor != NULL && callback_pool != NULL && callback_proxies != NULL);
  flight_set_render_target_descriptor_width(callback_descriptor, SCENE_WIDTH);
  flight_set_render_target_descriptor_height(callback_descriptor, SCENE_HEIGHT);
  void *callback_texture =
      flight_acquire_gl_render_texture(state, callback_pool, callback_descriptor);
  flight_free_render_target_descriptor(callback_descriptor);
  CHECK(callback_texture != NULL);
  CHECK(flight_prepare_gl_scene_2d_render(state, callback_proxies, root));
  void *callback_clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 1.0f);
  CHECK(callback_clear != NULL);
  GlRenderTextureCallbackProbe callback_probe = {state, callback_proxies, root, NULL, 0, false,
                                                  false};
  CHECK(flight_render_into_gl_render_texture(state, callback_texture, draw_into_gl_render_texture,
                                             &callback_probe, callback_clear));
  CHECK(callback_probe.calls == 1 && callback_probe.pass != NULL);
  CHECK(callback_probe.state_only_refused && callback_probe.end_refused);
  void *callback_explanation =
      flight_explain_gl_render_texture__texture2_d(state, callback_texture);
  CHECK(callback_explanation != NULL);
  CHECK(flight_get_gl_render_texture_explanation_status(callback_explanation) == 0);
  flight_free_gl_render_texture_explanation(callback_explanation);
  CHECK(!flight_end_gl_render_pass(state, callback_probe.pass));
  CHECK(!flight_render_into_gl_render_texture(state, callback_texture, NULL, &callback_probe,
                                              callback_clear));
  CHECK(callback_probe.calls == 1);
  flight_free_render_target_clear(callback_clear);
  flight_free_gl_scene_2d_render_proxies(callback_proxies);
  CHECK(flight_release_gl_render_texture(state, callback_pool, callback_texture));
  CHECK(flight_destroy_gl_render_texture_pool(state, callback_pool));
  flight_free_gl_render_texture_pool(callback_pool);
  flight_free_texture2_d_ref(callback_texture);

  CHECK(draw_frame(host, state, target, root, frame));
  for (size_t index = 0; index < sizeof PROBES / sizeof PROBES[0]; ++index) {
    CHECK(pixel_matches(frame, PROBES[index].x, PROBES[index].y, PROBES[index].second_frame));
  }
  CHECK(verify_vector_clip_without_stencil(host, state, root, red, frame) == 0);
  GlCustomRendererProbe custom_renderer = {
      .host = host,
      .enable = (void (*)(unsigned int))SDL_GL_GetProcAddress("glEnable"),
      .scissor = (void (*)(int, int, int, int))SDL_GL_GetProcAddress("glScissor"),
      .clear_color = (void (*)(float, float, float, float))SDL_GL_GetProcAddress("glClearColor"),
      .clear = (void (*)(unsigned int))SDL_GL_GetProcAddress("glClear"),
      .use_program = (void (*)(unsigned int))SDL_GL_GetProcAddress("glUseProgram"),
  };
  CHECK(custom_renderer.enable && custom_renderer.scissor && custom_renderer.clear_color &&
        custom_renderer.clear && custom_renderer.use_program);
  CHECK(!flight_register_gl_custom_node_renderer(state, FOREIGN_DRAW_KIND, NULL, &custom_renderer,
                                                 release_custom_gl_renderer));
  CHECK(custom_renderer.calls == 0 && custom_renderer.releases == 0);
  CHECK(flight_register_gl_custom_node_renderer(state, FOREIGN_DRAW_KIND, draw_custom_blue_rectangle,
                                                &custom_renderer, release_custom_gl_renderer));
  CHECK(flight_set_node_kind(red, FOREIGN_DRAW_KIND));
  CHECK(draw_frame(host, state, target, root, frame));
  CHECK(custom_renderer.calls == 1 && !custom_renderer.draw_reentered);
  CHECK(pixel_matches(frame, 12, 9, UINT32_C(0x0000ffff)));
  CHECK(pixel_matches(frame, 32, 18, UINT32_C(0x00ff00ff)));
  CHECK(pixel_matches(frame, 39, 23, UINT32_C(0x00ff00ff)));
  CHECK(pixel_matches(frame, 1, 1, UINT32_C(0xffffffff)));
  flight_register_gl_node_renderer(state, FOREIGN_DRAW_KIND, shape_renderer);
  CHECK(custom_renderer.releases == 1 && !custom_renderer.release_reentered);
  CHECK(flight_set_node_kind(red, CUSTOM_KIND));
#if defined(FLIGHT_HOST_IMAGE_WGPU)
  ShapeRasterizerProbe raster_probe = {0, 0, 0, UINT32_C(0x386fc8ff)};
  CHECK(flight_create_gl_shape_rasterizer(NULL, &raster_probe, release_gl_raster_shape) == NULL);
  CHECK(raster_probe.releases == 0);
  CHECK(flight_get_gl_shape_rasterizer(state) == NULL);
  FlightGlShapeRasterizer *rasterizer =
      flight_create_gl_shape_rasterizer(output_gl_raster_shape, &raster_probe,
                                        release_gl_raster_shape);
  CHECK(rasterizer != NULL);
  flight_register_gl_shape_rasterizer(state, rasterizer);
  FlightGlShapeRasterizer *registered = flight_get_gl_shape_rasterizer(state);
  CHECK(registered != NULL);
  flight_free_gl_shape_rasterizer(rasterizer);
  flight_free_gl_shape_rasterizer(registered);
  CHECK(raster_probe.releases == 0);
  const FlightBuiltinGlNodeRenderer *raster_renderer = flight_get_gl_raster_shape_renderer();
  CHECK(raster_renderer != NULL);
  flight_register_gl_node_renderer(state, CUSTOM_KIND, raster_renderer);
  CHECK(draw_frame(host, state, target, root, frame));
  CHECK(raster_probe.calls == 2 && raster_probe.command_count > 0);
  flight_register_gl_shape_rasterizer(state, NULL);
  CHECK(flight_get_gl_shape_rasterizer(state) == NULL);
  CHECK(raster_probe.releases == 1);
#endif
  CHECK(verify_gl_velocity_dispatch(state, root, frame) == 0);
  CHECK(verify_gl_forward_lights(state) == 0);

  void *cube_pass = flight_begin_gl_cube_render_face(state, cube, 2);
  CHECK(cube_pass != NULL);
  CHECK(!flight_end_gl_render_pass(state, cube_pass));
  CHECK(flight_end_gl_cube_render_face(state, cube_pass));
  flight_free_gl_render_pass(cube_pass);
  void *environment_texture = flight_get_gl_environment_capture_texture(cube);
  CHECK(environment_texture != NULL);
  flight_free_gl_texture_handle(environment_texture);
  flight_destroy_gl_cube_render_target(cube);
  flight_free_gl_cube_render_target(cube);
  flight_free_gl_cube_render_target(cube);

  void *effect_pass = flight_begin_gl_effect_pass(state, effect_state, NULL, -1);
  CHECK(effect_pass != NULL);
  CHECK(!flight_end_gl_render_pass(state, effect_pass));
  CHECK(flight_end_gl_effect_pass(state, effect_pass, effect_state, NULL, NULL, 0));
  flight_free_gl_render_pass(effect_pass);
  void *effect_output = flight_create_gl_velocity_target(state, SCENE_WIDTH, SCENE_HEIGHT);
  CHECK(effect_output != NULL);
  void *effect_clear = flight_create_render_target_clear_color(0.0f, 1.0f, 0.0f, 1.0f);
  effect_pass = flight_begin_gl_effect_pass(state, effect_state, effect_clear, -1);
  flight_free_render_target_clear(effect_clear);
  CHECK(effect_pass != NULL);
  CHECK(!flight_end_gl_effect_pass_to_target(state, effect_pass, effect_state, NULL, NULL, 0, NULL));
  CHECK(flight_end_gl_effect_pass_to_target(state, effect_pass, effect_state, NULL, NULL, 0, effect_output));
  flight_free_gl_render_pass(effect_pass);
  uint8_t effect_pixel[4];
  CHECK(read_gl_effect_pixel(state, effect_output, 1, 1, effect_pixel));
  CHECK(effect_pixel[0] == 0 && effect_pixel[1] == 255 && effect_pixel[2] == 0);
  effect_clear = flight_create_render_target_clear_color(0.0f, 0.0f, 0.0f, 0.0f);
  effect_pass = flight_begin_gl_effect_pass(state, effect_state, effect_clear, -1);
  flight_free_render_target_clear(effect_clear);
  CHECK(flight_end_gl_effect_pass_to_target(state, effect_pass, effect_state, NULL, NULL, 0, effect_output));
  flight_free_gl_render_pass(effect_pass);
  CHECK(read_gl_effect_pixel(state, effect_output, 1, 1, effect_pixel));
  CHECK(effect_pixel[1] == 0 && effect_pixel[3] == 0);
  flight_destroy_gl_texture_render_target(effect_output);
  flight_free_gl_texture_render_target(effect_output);
  flight_destroy_gl_effect_state(state, effect_state);
  flight_free_gl_effect_state(effect_state);
  free(frame);

  CHECK(flight_present_sdl_host_gl(host));
  int32_t exit_code = 0;
  int32_t status = flight_pump_sdl_host(host, &exit_code);
  CHECK(status == 0 || status == 1);

  flight_free_gl_screen_render_target(target);
  flight_free_gl_render_state(state);
  flight_free_node(background);
  flight_free_node(red);
  flight_free_node(green);
  flight_free_node(shapes);
  flight_free_node(root);
#if defined(FLIGHT_HOST_IMAGE_WGPU)
  flight_destroy_wgpu_image_host(image_host);
  CHECK(flight_is_wgpu_image_host_destroyed(image_host));
#endif
  CHECK(verify_gl_context_restore(host, gl_capability, app_window, host_surface) == 0);

  /* Destroying the host makes every handle it lent stale, the host's own included. */
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_gl_capability(host) == NULL);
  CHECK(flight_create_gl_surface(gl_capability, app_window, SCENE_WIDTH, SCENE_HEIGHT, NULL) ==
        NULL);
  CHECK(flight_create_gl_surface_from_native_handle(gl_capability, host_surface, NULL) == NULL);
  flight_free_app_window_ref(app_window);
  CHECK(!flight_present_sdl_host_gl(host));
  CHECK(flight_create_gl_cube_render_target(state, 4.0f, NULL) == NULL);
  flight_free_gl_cube_render_target(host_owned_cube);
  CHECK(flight_create_gl_screen_render_target(host, SCENE_WIDTH, SCENE_HEIGHT) == NULL);
  flight_destroy_sdl_host(host);
#ifdef FLIGHT_FFI_DELIBERATE_LEAK
  CHECK(flight_create_display_object() != NULL);
#endif
  printf("flight-ffi sdl gl render: ok\n");
  return 0;
}
