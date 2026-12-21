#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <threads.h>
#include <time.h>

#include "flight_ffi.h"

#define TITLE "flight-ffi SDL WGPU window"
#define SHAPE_SVG                                                                                \
  "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"12\" height=\"10\">"                     \
  "<rect x=\"0\" y=\"0\" width=\"12\" height=\"10\" fill=\"#ffffff\"/>"                    \
  "</svg>"
#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                      \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

struct observation {
  FlightSdlGlHost *host;
  void *canvas_routes;
  void *canvas_capability;
  void *canvas_surface;
  bool moved;
  bool checked_run;
};

struct surface_completion {
  void *value;
  char *error;
  unsigned calls;
};

#if defined(FLIGHT_HOST_IMAGE_WGPU)
struct shape_rasterizer_probe {
  size_t calls;
  size_t command_count;
  size_t releases;
  uint32_t color;
};

static uint32_t output_wgpu_raster_shape(void *opaque, size_t command_count) {
  struct shape_rasterizer_probe *probe = opaque;
  probe->calls++;
  probe->command_count = command_count;
  return probe->color;
}

static void release_wgpu_raster_shape(void *opaque) {
  struct shape_rasterizer_probe *probe = opaque;
  probe->releases++;
}
#endif

// Every failed pump records why, where flight_explain_sdl_host_failure reads it.
static bool pump_failure_says(const char *needle) {
  char *reason = flight_explain_sdl_host_failure();
  bool found = reason != NULL && strstr(reason, needle) != NULL;
  if (!found) {
    fprintf(stderr, "pump failure explanation lacks \"%s\": %s\n", needle,
            reason == NULL ? "(none)" : reason);
  }
  flight_free_string(reason);
  return found;
}

static void complete_surface(void *opaque, void *value, char *error) {
  struct surface_completion *completion = opaque;
  completion->value = value;
  completion->error = error;
  completion->calls++;
}

static void pointer_moved(void *opaque, void *data) {
  struct observation *seen = opaque;
  if (flight_get_input_pointer_data_x(data) == 24.0 &&
      flight_get_input_pointer_data_y(data) == 20.0) {
    seen->moved = true;
  }
}

static bool stop_after_frame(void *opaque, double elapsed_ms) {
  struct observation *seen = opaque;
  flight_destroy_sdl_host(seen->host);
  seen->checked_run = elapsed_ms >= 0.0 &&
                      !flight_run_sdl_host(seen->host, stop_after_frame, seen) &&
                      flight_get_sdl_host_wgpu_device(seen->host) != NULL &&
                      flight_pump_sdl_host(seen->host, NULL) == -1 &&
                      pump_failure_says("flight_run_sdl_host");
  return false;
}

static int refuse_foreign_thread(void *opaque) {
  struct observation *seen = opaque;
  CHECK(flight_get_sdl_host_input_source(seen->host) == NULL);
  CHECK(flight_get_sdl_host_canvas_capability(seen->host) == NULL);
  CHECK(flight_get_sdl_host_wgpu_device(seen->host) == NULL);
  CHECK(flight_get_sdl_host_shell_external_capability(seen->host) == NULL);
  CHECK(flight_create_canvas_host_surface(seen->canvas_routes, seen->canvas_capability, 2.0, 3.0) ==
        NULL);
  CHECK(flight_get_canvas_host_surface(seen->canvas_routes, seen->canvas_surface) == NULL);
  CHECK(flight_pump_sdl_host(seen->host, NULL) == -1);
  flight_destroy_sdl_host(seen->host);
  return 0;
}

#if !defined(FLIGHT_TEST_SHAPE_ONLY)
static bool presents_red_pixel(void) {
  FILE *pixels = popen(
      "window=$(xdotool search --onlyvisible --name '^" TITLE "$' | head -1) && "
      "[ -n \"$window\" ] && "
      "xwd -silent -id \"$window\" | convert xwd:- -crop 1x1+8+8 -depth 8 rgb:-", "r");
  if (pixels == NULL) {
    return false;
  }
  unsigned char rgb[3];
  size_t count = fread(rgb, 1, sizeof rgb, pixels);
  return pclose(pixels) == 0 && count == sizeof rgb && rgb[0] > 240 && rgb[1] < 16 && rgb[2] < 16;
}
#endif

int main(void) {
  char *preferred_before_window = flight_get_sdl_preferred_locale(0);
  CHECK(preferred_before_window && strcmp(preferred_before_window, "fr-CA") == 0);
  flight_free_string(preferred_before_window);
  CHECK(!flight_get_sdl_preferred_locale(UINT32_MAX));
  char *home = flight_get_sdl_user_folder(0);
  CHECK(home && home[0] == '/');
  flight_free_string(home);
  CHECK(!flight_get_sdl_user_folder(UINT32_MAX));
  void *options = flight_create_sdl_host_wgpu_options(TITLE, 64.0, 48.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL WGPU window creation: %s\n", reason == NULL ? "unknown error" : reason);
    flight_free_string(reason);
    return 1;
  }
  void *device = flight_get_sdl_host_wgpu_device(host);
  void *capability = flight_get_sdl_host_wgpu_capability(host);
  void *surface = flight_create_sdl_host_surface(host);
  void *rumble = flight_get_sdl_host_gamepad_rumble_capability(host);
  CHECK(rumble != NULL);
  void *ingress = flight_get_sdl_host_input_ingress_capability(host);
  void *source = flight_get_sdl_host_input_source(host);
  void *cursor_position = flight_get_sdl_host_input_cursor_position_capability(host);
  void *lifecycle = flight_get_sdl_host_lifecycle_capability(host);
  void *app_cap = flight_get_sdl_host_app_loop_capability(host);
  void *paths = flight_get_sdl_host_app_path_capability(host);
  CHECK(paths);
  char *app_dir = flight_get_app_path(paths);
  char *exe = flight_get_app_executable_path(paths);
  CHECK(app_dir && exe && app_dir[0] == '/' && strncmp(exe, app_dir, strlen(app_dir)) == 0);
  for (uint32_t kind = 0; kind < 3; ++kind) {
    char *folder = flight_get_app_directory_path(paths, kind);
    CHECK(folder && folder[0] == '/');
    flight_free_string(folder);
  }
  flight_free_string(app_dir);
  flight_free_string(exe);
  void *locale_cap = flight_get_sdl_host_app_locale_capability(host);
  void *shell_external = flight_get_sdl_host_shell_external_capability(host);
  void *canvas_capability = flight_get_sdl_host_canvas_capability(host);
  void *canvas_routes = flight_create_canvas_host_surfaces();
  CHECK(device && capability && surface && ingress && source && cursor_position && lifecycle &&
        app_cap && locale_cap && shell_external && canvas_capability && canvas_routes);
  CHECK(flight_set_sdl_host_cursor(host, "pointer"));
  CHECK(flight_set_sdl_host_cursor(host, "none"));
  CHECK(flight_set_sdl_host_cursor(host, NULL));
  CHECK(flight_set_input_cursor_position(cursor_position, source, 8.0, 8.0));
  CHECK(!flight_set_input_cursor_position(cursor_position, source, NAN, 8.0));
  char *locale = flight_get_app_locale(locale_cap);
  char *system_locale = flight_get_app_system_locale(locale_cap);
  CHECK(locale && system_locale);
  CHECK(strcmp(locale, "fr-CA") == 0);
  CHECK(strcmp(system_locale, "fr-CA") == 0);
  void *preferred = flight_vec_string_create();
  CHECK(preferred);
  flight_get_app_preferred_system_languages(preferred, locale_cap);
  CHECK(flight_vec_string_len(preferred) == 2);
  const char *expected_locales[] = {"fr-CA", "en-US"};
  for (uint32_t i = 0; i < flight_vec_string_len(preferred); ++i) {
    char *tag = flight_vec_string_get(preferred, i);
    char *indexed = flight_get_sdl_host_preferred_locale(host, i);
    CHECK(tag && indexed && strcmp(tag, expected_locales[i]) == 0 && strcmp(indexed, tag) == 0);
    flight_free_string(indexed);
    flight_free_string(tag);
  }
  CHECK(!flight_get_sdl_host_preferred_locale(host, UINT32_MAX));
  CHECK(!flight_get_sdl_host_preferred_locale(NULL, 0));
  flight_vec_string_free(preferred);
  flight_free_string(locale);
  flight_free_string(system_locale);
  struct surface_completion wrapped_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, surface, NULL, complete_surface,
                                                &wrapped_surface);
  CHECK(wrapped_surface.calls == 1 && wrapped_surface.error == NULL &&
        wrapped_surface.value != NULL);
  flight_destroy_wgpu_surface(capability, wrapped_surface.value);
  flight_free_wgpu_surface_ref(wrapped_surface.value);
  void *canvas_surface =
      flight_create_canvas_host_surface(canvas_routes, canvas_capability, 32.0, 24.0);
  CHECK(canvas_surface != NULL);
  void *canvas_copy = flight_get_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(canvas_copy != NULL);
  flight_free_host_canvas_capability(canvas_copy);
  CHECK(flight_get_sdl_host_gl_capability(host) == NULL);
  CHECK(flight_get_sdl_host_window_capabilities(host) != NULL);
  CHECK(flight_get_sdl_host_window_geometry_capability(host) != NULL);
  CHECK(flight_get_sdl_host_window_visibility_capability(host) != NULL);
  CHECK(!flight_make_sdl_host_gl_context_current(host));

  struct observation seen = {host, canvas_routes, canvas_capability, canvas_surface, false, false};
  thrd_t thread;
  int denied = 1;
  CHECK(thrd_create(&thread, refuse_foreign_thread, &seen) == thrd_success);
  CHECK(thrd_join(thread, &denied) == thrd_success && denied == 0);
  CHECK(flight_get_sdl_host_wgpu_device(host) == device);
  canvas_copy = flight_get_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(canvas_copy != NULL);
  flight_free_host_canvas_capability(canvas_copy);
  flight_destroy_canvas_host_surface(canvas_routes, canvas_surface);
  CHECK(flight_get_canvas_host_surface(canvas_routes, canvas_surface) == NULL);
  flight_free_canvas_surface_ref(canvas_surface);

  void *manager = flight_create_input_manager();
  void *app = flight_create_app_loop();
  CHECK(manager != NULL && app != NULL);
  void *connection =
      flight_connect_input_manager_on_pointer_move(manager, pointer_moved, &seen, NULL, 0, false, NULL);
  CHECK(connection != NULL);
  flight_attach_pointer_input(ingress, manager, source, NULL);
  flight_attach_relative_pointer_input(ingress, manager, source, NULL);
  flight_start_app_loop(app_cap, lifecycle, app, NULL);
  CHECK(flight_get_app_loop_is_running(app));
  CHECK(flight_pump_sdl_host(host, NULL) == 0);

#if defined(FLIGHT_HOST_IMAGE_WGPU)
  FlightWgpuImageHost *image_host = flight_create_wgpu_image_host();
  void *image_capability = flight_get_wgpu_image_host_capability(image_host);
  void *state_options = flight_create_wgpu_render_state_options();
  CHECK(image_host != NULL && image_capability != NULL && state_options != NULL);
  CHECK(flight_set_wgpu_render_state_options_hosts(state_options, canvas_capability,
                                                   image_capability));
  void *state = flight_create_wgpu_render_state(device, state_options);
  flight_free_wgpu_render_state_options(state_options);
#else
  void *state = flight_create_wgpu_render_state(device, NULL);
#endif
  void *target = flight_create_sdl_host_render_target(host);
  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  CHECK(state && target && proxies);
  CHECK(flight_create_sdl_host_render_target(host) == target);
  void *clear = flight_create_render_target_clear_color(1.0f, 0.0f, 0.0f, 1.0f);
  CHECK(clear != NULL);
  const struct timespec delay = {0, 20000000};
#if defined(FLIGHT_TEST_SHAPE_ONLY)
  FlightWgpuRenderPassHandle *initial_pass = flight_begin_wgpu_render_pass(state, target, clear);
  CHECK(initial_pass != NULL);
  CHECK(flight_end_wgpu_render_pass(initial_pass));
  flight_free_wgpu_render_pass_handle(initial_pass);
  bool presented = true;
#else
  bool presented = false;
  for (unsigned attempt = 0; attempt < 20; ++attempt) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, clear);
    CHECK(pass != NULL);
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    thrd_sleep(&delay, NULL);
    if (presents_red_pixel()) {
      presented = true;
      break;
    }
  }
#endif
  CHECK(presented);
#if defined(FLIGHT_HOST_IMAGE_WGPU)
  FlightNode *shape_root = flight_create_display_object();
  FlightNode *shape_scene = flight_create_scene2d_from_svg_document(SHAPE_SVG, NULL, NULL);
  CHECK(shape_root != NULL && shape_scene != NULL && flight_get_node_child_count(shape_scene) == 1);
  FlightNode *shape = flight_get_node_child_at(shape_scene, 0);
  CHECK(shape != NULL);
  flight_free_node(flight_add_node_child(shape_root, shape_scene));
  char *root_kind = flight_get_node_kind(shape_root);
  char *scene_kind = flight_get_node_kind(shape_scene);
  char *shape_kind = flight_get_node_kind(shape);
  CHECK(root_kind != NULL && scene_kind != NULL && shape_kind != NULL);
  flight_register_wgpu_standard_material(state);
  flight_register_wgpu_scene2d_render_preset(state);
  const FlightBuiltinWgpuNodeRenderer *scene_renderer = flight_get_wgpu_scene2d_renderer();
  const FlightBuiltinWgpuNodeRenderer *raster_renderer = flight_get_wgpu_raster_shape_renderer();
  CHECK(scene_renderer != NULL && raster_renderer != NULL);
  flight_register_wgpu_node_renderer(state, root_kind, scene_renderer);
  flight_register_wgpu_node_renderer(state, scene_kind, scene_renderer);
  flight_register_wgpu_node_renderer(state, shape_kind, raster_renderer);
  flight_free_string(root_kind);
  flight_free_string(scene_kind);
  flight_free_string(shape_kind);

  struct shape_rasterizer_probe raster_probe = {0, 0, 0, UINT32_C(0xd14f37ff)};
  CHECK(flight_create_wgpu_shape_rasterizer(NULL, &raster_probe, release_wgpu_raster_shape) == NULL);
  CHECK(raster_probe.releases == 0);
  CHECK(flight_get_wgpu_shape_rasterizer(state) == NULL);
  FlightWgpuShapeRasterizer *rasterizer =
      flight_create_wgpu_shape_rasterizer(output_wgpu_raster_shape, &raster_probe,
                                          release_wgpu_raster_shape);
  CHECK(rasterizer != NULL);
  flight_register_wgpu_shape_rasterizer(state, rasterizer);
  FlightWgpuShapeRasterizer *registered = flight_get_wgpu_shape_rasterizer(state);
  CHECK(registered != NULL);
  flight_free_wgpu_shape_rasterizer(rasterizer);
  flight_free_wgpu_shape_rasterizer(registered);
  CHECK(raster_probe.releases == 0);
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, shape_root));
  FlightWgpuRenderPassHandle *shape_pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(shape_pass != NULL);
  CHECK(flight_render_wgpu_scene2d(shape_pass, proxies, shape_root, NULL));
  CHECK(flight_end_wgpu_render_pass(shape_pass));
  flight_free_wgpu_render_pass_handle(shape_pass);
  CHECK(raster_probe.calls == 1 && raster_probe.command_count > 0);
  flight_register_wgpu_shape_rasterizer(state, NULL);
  CHECK(flight_get_wgpu_shape_rasterizer(state) == NULL);
  CHECK(raster_probe.releases == 1);
  flight_free_node(shape);
  flight_free_node(shape_scene);
  flight_free_node(shape_root);
#endif
#if defined(FLIGHT_TEST_SHAPE_ONLY)
  flight_stop_app_loop(app);
  flight_detach_pointer_input(manager, source);
  flight_detach_relative_pointer_input(manager, source);
  flight_free_signal_connection(connection);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_render_target_clear(clear);
  flight_destroy_wgpu_image_host(image_host);
  CHECK(flight_is_wgpu_image_host_destroyed(image_host));
  flight_destroy_sdl_host(host);
  flight_free_input_manager_ref(manager);
  flight_free_app_loop_ref(app);
  flight_free_canvas_host_surfaces(canvas_routes);
  puts("flight-ffi SDL WGPU shape rasterizer: ok");
  return 0;
#endif
  CHECK(system("xdotool search --onlyvisible --name '^" TITLE "$' mousemove --window %1 24 20") == 0);
  for (unsigned attempt = 0; attempt < 20 && !seen.moved; ++attempt) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    thrd_sleep(&delay, NULL);
  }
  CHECK(seen.moved);
  flight_stop_app_loop(app);
  flight_detach_pointer_input(manager, source);
  flight_detach_relative_pointer_input(manager, source);
  flight_free_signal_connection(connection);

  FlightWgpuRenderPassHandle *open = flight_begin_wgpu_render_pass(state, target, clear);
  CHECK(open != NULL);
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_wgpu_device(host) == device);
  CHECK(flight_end_wgpu_render_pass(open));
  flight_free_wgpu_render_pass_handle(open);
  flight_free_render_target_clear(clear);
  CHECK(flight_run_sdl_host(host, stop_after_frame, &seen));
  CHECK(seen.checked_run);
  CHECK(flight_pump_sdl_host(host, NULL) == 1);
  flight_destroy_sdl_host(host);
  CHECK(flight_pump_sdl_host(host, NULL) == -1);
  CHECK(pump_failure_says("refused"));
  CHECK(!flight_reset_input_gamepad_rumble(rumble, 0));
  CHECK(flight_get_sdl_host_wgpu_device(host) == NULL);
  CHECK(flight_get_sdl_host_canvas_capability(host) == NULL);
  CHECK(flight_get_sdl_host_app_path_capability(host) == NULL);
  CHECK(flight_get_sdl_host_app_locale_capability(host) == NULL);
  CHECK(flight_get_sdl_host_shell_external_capability(host) == NULL);
  CHECK(!flight_set_sdl_host_cursor(host, "pointer"));
  CHECK(!flight_set_input_cursor_position(cursor_position, source, 8.0, 8.0));
  CHECK(flight_create_canvas_host_surface(canvas_routes, canvas_capability, 1.0, 1.0) == NULL);
  CHECK(flight_create_sdl_host_surface(host) == NULL);
  struct surface_completion stale_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(capability, surface, NULL, complete_surface,
                                                &stale_surface);
  CHECK(stale_surface.calls == 1 && stale_surface.value == NULL && stale_surface.error != NULL);
  flight_free_string(stale_surface.error);
  CHECK(flight_create_wgpu_render_state(device, NULL) == NULL);
  CHECK(flight_begin_wgpu_render_pass(state, target, NULL) == NULL);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
#if defined(FLIGHT_HOST_IMAGE_WGPU)
  flight_destroy_wgpu_image_host(image_host);
  CHECK(flight_is_wgpu_image_host_destroyed(image_host));
#endif
  flight_free_input_manager_ref(manager);
  flight_free_app_loop_ref(app);
  flight_free_canvas_host_surfaces(canvas_routes);
  puts("flight-ffi SDL WGPU window: ok");
  return 0;
}
