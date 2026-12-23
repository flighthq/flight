/* Run on a private X11 display. Exercises the same screen target used for real presentation. */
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
#include "power_keep_awake.h"

#define TITLE "Flight wgpu C window"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

#include "native_wait.h"

static int wait_host(void *host, uint32_t timeout_ms) {
  return (int)flight_pump_winit_host_timeout(host, timeout_ms, NULL);
}

struct input_observation {
  FlightWinitHost *host;
  bool moved;
  bool reentry_refused;
  bool gamepad_connected;
};

struct window_carriers {
  FlightWinitHost *host;
  void *wgpu;
  void *device;
  void *surface;
  void *target;
  void *state;
};

struct run_observation {
  FlightWinitHost *host;
  unsigned frames;
  double time_ms;
  bool valid;
};

struct surface_completion {
  void *value;
  char *error;
  unsigned calls;
};

struct fullscreen_completion {
  bool value;
  bool has_error;
  unsigned calls;
};

static void complete_surface(void *opaque, void *value, char *error) {
  struct surface_completion *completion = opaque;
  completion->value = value;
  completion->error = error;
  completion->calls++;
}

static void complete_fullscreen(void *opaque, bool value, char *error) {
  struct fullscreen_completion *completion = opaque;
  completion->value = value;
  completion->has_error = error != NULL;
  completion->calls++;
  flight_free_string(error);
}

static bool run_frame(void *opaque, double time_ms) {
  struct run_observation *observation = opaque;
  observation->valid = observation->valid && time_ms >= observation->time_ms &&
                       flight_pump_winit_host(observation->host, NULL) == 2u &&
                       !flight_destroy_winit_host(observation->host);
  observation->time_ms = time_ms;
  return ++observation->frames < 3u;
}

static int verify_blocking_run(FlightWinitHost *host) {
  struct run_observation observation = {host, 0u, 0.0, true};
  CHECK(!flight_run_winit_host(host, NULL, &observation));
  CHECK(flight_run_winit_host(host, run_frame, &observation));
  CHECK(observation.frames == 3u && observation.valid);
  CHECK(!flight_run_winit_host(host, run_frame, &observation));
  CHECK(flight_pump_winit_host(host, NULL) == 2u);
  CHECK(flight_destroy_winit_host(host));
  CHECK(!flight_wake_native_event_loop(wake));
  flight_free_native_wake(wake);
  CHECK(!flight_run_winit_host(host, run_frame, &observation));
  CHECK(observation.frames == 3u);
  puts("flight-ffi wgpu window blocking run: ok");
  return 0;
}

static void pointer_moved(void *opaque, void *event) {
  struct input_observation *input = opaque;
  if (flight_get_input_pointer_data_x(event) == 24.0 &&
      flight_get_input_pointer_data_y(event) == 20.0) {
    input->moved = true;
    input->reentry_refused = flight_pump_winit_host(input->host, NULL) == 2u &&
                             !flight_destroy_winit_host(input->host);
  }
}

static void gamepad_connected(void *opaque, void *event) {
  (void)event;
  ((struct input_observation *)opaque)->gamepad_connected = true;
}

static void render_tick(void *opaque) {
  unsigned *ticks = opaque;
  ++*ticks;
}

static int verify_foreign_thread(void *opaque) {
  const struct window_carriers *window = opaque;
  CHECK(flight_get_winit_host_wgpu_device(window->host) == NULL);
  CHECK(flight_get_winit_host_element_fullscreen_capability(window->host) == NULL);
  CHECK(flight_get_winit_host_fullscreen_target(window->host) == NULL);
  CHECK(flight_get_winit_host_power_capabilities(window->host) == NULL);
  CHECK(flight_get_winit_host_power_keep_awake_capability(window->host) == NULL);
  CHECK(flight_get_winit_host_window_attention_capability(window->host) == NULL);
  CHECK(flight_get_winit_host_shell_external_capability(window->host) == NULL);
  CHECK(flight_create_winit_host_surface(window->host) == NULL);
  CHECK(!flight_request_winit_host_pointer_lock(window->host, true));
  CHECK(flight_poll_winit_host_pointer_lock(window->host) == -2);
  CHECK(!flight_enable_winit_host_screen_copy(window->host));
  CHECK(flight_create_winit_host_render_target(window->host) == NULL);
  CHECK(flight_create_wgpu_render_state(window->device, NULL) == NULL);
  CHECK(flight_create_wgpu_screen_render_target(window->wgpu, window->device, window->surface,
                                                NULL) == NULL);
  CHECK(flight_begin_wgpu_render_pass(window->state, window->target, NULL) == NULL);
  CHECK(flight_pump_winit_host(window->host, NULL) == 2u);
  CHECK(!flight_destroy_winit_host(window->host));
  return 0;
}

static bool presents_red_pixel(void) {
  FILE *pixels = popen(
      "window=$(xdotool search --onlyvisible --name '^" TITLE "$' | head -1) && "
      "[ -n \"$window\" ] && "
      "xwd -silent -id \"$window\" | convert xwd:- -crop 1x1+8+8 -depth 8 rgb:-",
      "r");
  if (pixels == NULL) {
    return false;
  }
  unsigned char rgb[3];
  size_t size = fread(rgb, 1, sizeof rgb, pixels);
  int status = pclose(pixels);
  return status == 0 && size == sizeof rgb && rgb[0] == 255u && rgb[1] == 0u && rgb[2] == 0u;
}

static int verify_locale(FlightWinitHost *host) {
  CHECK(flight_get_winit_host_message_dialog(host) != NULL);
  void *paths = flight_get_winit_host_app_path_capability(host);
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
  void *locale_cap = flight_get_winit_host_app_locale_capability(host);
  CHECK(locale_cap);
  char *locale = flight_get_app_locale(locale_cap);
  char *system_locale = flight_get_app_system_locale(locale_cap);
  CHECK(locale && system_locale);
  CHECK(strcmp(locale, "fr-CA") == 0);
  CHECK(strcmp(system_locale, "en-US") == 0);
  void *preferred = flight_vec_string_create();
  CHECK(preferred);
  flight_get_app_preferred_system_languages(preferred, locale_cap);
  CHECK(flight_vec_string_len(preferred) == 3);
  const char *expected_locales[] = {"fr-CA", "fr", "en-US"};
  for (uint32_t i = 0; i < flight_vec_string_len(preferred); ++i) {
    char *tag = flight_vec_string_get(preferred, i);
    char *indexed = flight_get_winit_host_preferred_locale(host, i);
    CHECK(tag && indexed && strcmp(tag, expected_locales[i]) == 0 && strcmp(indexed, tag) == 0);
    flight_free_string(indexed);
    flight_free_string(tag);
  }
  CHECK(!flight_get_winit_host_preferred_locale(host, UINT32_MAX));
  CHECK(!flight_get_winit_host_preferred_locale(NULL, 0));
  flight_vec_string_free(preferred);
  flight_free_string(locale);
  flight_free_string(system_locale);
  return 0;
}

struct pointer_lock_completion {
  uint32_t reason;
  bool has_error;
  unsigned calls;
};

static void count_signal(void *opaque) { ++*(unsigned *)opaque; }

static void complete_pointer_lock(void *opaque, void *value, char *error) {
  struct pointer_lock_completion *completion = opaque;
  completion->calls += 1;
  completion->has_error = error != NULL;
  if (error != NULL) {
    flight_free_string(error);
  }
  if (value != NULL) {
    completion->reason = flight_get_input_pointer_lock_request_outcome_reason(value);
    flight_free_input_pointer_lock_request_outcome(value);
  }
}

/* The window and input records lent by the host reach the SDK's window functions. */
static int verify_window_controls(FlightWinitHost *host) {
  const struct timespec delay = {0, 20000000};
  void *visibility = flight_get_winit_host_window_visibility_capability(host);
  void *attention = flight_get_winit_host_window_attention_capability(host);
  void *drop_file = flight_get_winit_host_input_drop_file_capability(host);
  void *focus = flight_get_winit_host_input_focus_capability(host);
  void *pointer_lock = flight_get_winit_host_input_pointer_lock_capability(host);
  void *target = flight_get_winit_host_input_target(host);
  void *window = flight_create_app_window();
  void *lock_state = flight_create_app_pointer_lock_state();
  CHECK(visibility && attention && drop_file && focus && pointer_lock && target && window &&
        lock_state);
  CHECK(flight_get_winit_host_window_capabilities(host) != NULL);

  unsigned activated = 0;
  unsigned deactivated = 0;
  void *activate =
      flight_connect_app_window_on_activate(window, count_signal, &activated, NULL, 0, false, NULL);
  void *deactivate = flight_connect_app_window_on_deactivate(window, count_signal, &deactivated,
                                                             NULL, 0, false, NULL);
  CHECK(activate && deactivate);
  flight_attach_window_visibility(visibility, window);
  flight_hide_window(visibility, window);
  flight_show_window(visibility, window);
  /* X11 confirms the rapid hide/show through mapping events, possibly in separate pumps. */
  for (unsigned attempt = 0; attempt < 100 && (!deactivated || !activated); ++attempt) {
    CHECK(flight_pump_winit_host(host, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
  CHECK(flight_pump_winit_host(host, NULL) == 0u);
  CHECK(deactivated == 1u && activated == 1u);

  flight_attach_window_drop_file(drop_file, window, target);
  flight_attach_window_focus(focus, window, target);
  flight_request_window_attention(attention, window, true);
  flight_request_window_attention(attention, window, false);

  CHECK(flight_poll_winit_host_pointer_lock(host) == -2);
  CHECK(flight_request_winit_host_pointer_lock(host, true));
  CHECK(flight_is_winit_host_pointer_lock_pending(host));
  CHECK(flight_is_winit_host_pointer_lock_pending(host));
  CHECK(!flight_request_winit_host_pointer_lock(host, false));
  int result = flight_poll_winit_host_pointer_lock(host);
  CHECK(result == 0 || result == 3);
  CHECK(!flight_is_winit_host_pointer_lock_pending(host));
  CHECK(flight_poll_winit_host_pointer_lock(host) == -2);
  if (result == 0) {
    CHECK(flight_request_winit_host_pointer_lock(host, false));
    CHECK(flight_poll_winit_host_pointer_lock(host) == 0);
  }
  struct pointer_lock_completion locked = {0u, false, 0u};
  flight_lock_app_input_pointer(lock_state, pointer_lock, target, complete_pointer_lock, &locked);
  CHECK(locked.calls == 1u && !locked.has_error);
  thrd_sleep(&delay, NULL);
  CHECK(flight_pump_winit_host(host, NULL) == 0u);

  /* Window state reports, icon pixels, display modes and exclusive fullscreen. */
  void *state = flight_get_winit_host_window_state_capability(host);
  void *appearance = flight_get_winit_host_window_appearance_capability(host);
  void *fullscreen = flight_get_winit_host_window_fullscreen_capability(host);
  void *display_mode = flight_get_winit_host_screen_display_mode_capability(host);
  void *text_input = flight_get_winit_host_input_text_input_capability(host);
  void *source = flight_get_winit_host_input_source(host);
  CHECK(state && appearance && fullscreen && display_mode && text_input && source);
  flight_attach_window_state(state, window);
  flight_detach_window_state(window);
  const uint8_t icon[16] = {255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255};
  CHECK(flight_set_window_icon_pixels(appearance, window, 2u, 2u, (void *)icon, sizeof icon));
  CHECK(!flight_set_window_icon_pixels(appearance, window, 2u, 2u, (void *)icon, 15u));
  void *modes = flight_vec_screen_mode_create();
  CHECK(modes);
  bool listed = flight_get_screen_display_modes(modes, display_mode, 1.0);
  CHECK(listed == (flight_vec_screen_mode_len(modes) > 0u));
  for (size_t index = 0; index < flight_vec_screen_mode_len(modes); ++index) {
    void *mode = flight_vec_screen_mode_get(modes, index);
    double width = flight_get_screen_mode_width(mode);
    double height = flight_get_screen_mode_height(mode);
    CHECK(width > 0.0 && height > 0.0);
    void *closest = flight_get_screen_closest_display_mode(
        modes, width, height, flight_get_screen_mode_refresh_rate(mode));
    CHECK(closest && flight_get_screen_mode_width(closest) == width);
    CHECK(flight_get_screen_mode_height(closest) == height);
    flight_free_screen_mode(closest);
  }
  CHECK(!flight_get_screen_display_modes(modes, display_mode, 0.0));
  CHECK(flight_vec_screen_mode_len(modes) == 0u);
  CHECK(!flight_get_screen_closest_display_mode(modes, 800.0, 600.0, 60.0));
  flight_vec_screen_mode_free(modes);
  void *unlisted = flight_create_screen_mode();
  CHECK(unlisted);
  CHECK(!flight_set_window_exclusive_fullscreen(fullscreen, window, 1.0, unlisted));
  flight_free_screen_mode(unlisted);
  void *area = flight_create_input_text_candidate_rectangle();
  CHECK(area);
  flight_set_input_text_candidate_rectangle_x(area, 10.0f);
  flight_set_input_text_candidate_rectangle_y(area, 12.0f);
  flight_set_input_text_candidate_rectangle_width(area, 2.0f);
  flight_set_input_text_candidate_rectangle_height(area, 20.0f);
  CHECK(flight_set_input_text_candidate_rectangle(text_input, source, area));
  flight_free_input_text_candidate_rectangle(area);
  /* The cursor moves to window-relative logical pixels on X11; a non-finite position is refused. */
  void *cursor = flight_get_winit_host_input_cursor_position_capability(host);
  CHECK(cursor);
  CHECK(flight_set_input_cursor_position(cursor, source, 8.0, 6.0));
  CHECK(!flight_set_input_cursor_position(cursor, source, NAN, 6.0));
  CHECK(flight_pump_winit_host(host, NULL) == 0u);

  flight_free_signal_connection(activate);
  flight_free_signal_connection(deactivate);
  flight_free_app_pointer_lock_state_ref(lock_state);
  flight_free_app_window_ref(window);
  flight_free_input_target_handle_ref(target);
  return 0;
}

int main(void) {
  char *preferred_before_window = flight_get_winit_preferred_locale(0);
  CHECK(preferred_before_window && strcmp(preferred_before_window, "fr-CA") == 0);
  flight_free_string(preferred_before_window);
  CHECK(!flight_get_winit_preferred_locale(UINT32_MAX));
  const struct timespec delay = {0, 20000000};
  CHECK(getenv("FLIGHT_FFI_PRIVATE_X11") != NULL);
  CHECK(flight_create_winit_host(TITLE, 0u, 48u, true, 0u) == NULL);
  CHECK(flight_create_winit_host(TITLE, 64u, 48u, true, 3u) == NULL);
  /* High performance is a hint: a machine with one adapter still opens it. */
  FlightWinitHost *host = flight_create_winit_host(TITLE, 64u, 48u, true, 2u);
  CHECK(host != NULL);
  void *native = flight_get_winit_host_native_window(host);
  CHECK(native && native == flight_get_winit_host_native_window(host));
  FlightNativeWindowDescriptor descriptor = {.struct_size = sizeof(descriptor)};
  CHECK(flight_get_native_window_descriptor(native, &descriptor));
  CHECK(descriptor.kind == 1 && descriptor.display && descriptor.window);
  FlightNativeWake *wake = flight_create_native_window_wake(native);
  CHECK(check_wait(host, wake, wait_host, descriptor.window) == 0);
  char *mode = flight_get_winit_host_surface_alpha_mode(host);
  CHECK(mode != NULL);
  CHECK(strcmp(mode, "opaque") == 0 || strcmp(mode, "inherit") == 0 ||
        strcmp(mode, "auto") == 0 || strcmp(mode, "premultiplied") == 0 ||
        strcmp(mode, "postmultiplied") == 0);
  flight_free_string(mode);
  char *adapter_name = flight_get_winit_host_adapter_name(host);
  char *adapter_backend = flight_get_winit_host_adapter_backend(host);
  CHECK(adapter_name != NULL && adapter_name[0] != '\0');
  CHECK(adapter_backend != NULL && adapter_backend[0] != '\0');
  if (strstr(adapter_name, "llvmpipe") != NULL) {
    CHECK(flight_is_winit_host_software_adapter(host));
  }
  flight_free_string(adapter_backend);
  flight_free_string(adapter_name);
  CHECK(verify_locale(host) == 0);
  CHECK(flight_set_winit_host_cursor(host, "pointer"));
  CHECK(flight_set_winit_host_cursor(host, "none"));
  CHECK(flight_set_winit_host_cursor(host, NULL));
  if (getenv("FLIGHT_FFI_WINIT_BLOCKING") != NULL) {
    return verify_blocking_run(host);
  }
  void *device = flight_get_winit_host_wgpu_device(host);
  void *wgpu = flight_get_winit_host_wgpu_capability(host);
  void *surface = flight_create_winit_host_surface(host);
  void *app_cap = flight_get_winit_host_app_loop_capability(host);
  void *lifecycle = flight_get_winit_host_lifecycle_capability(host);
  void *ingress = flight_get_winit_host_input_ingress_capability(host);
  void *source = flight_get_winit_host_input_source(host);
  void *fullscreen = flight_get_winit_host_element_fullscreen_capability(host);
  void *fullscreen_target = flight_get_winit_host_fullscreen_target(host);
  void *shell_external = flight_get_winit_host_shell_external_capability(host);
  const void *power = flight_get_winit_host_power_capabilities(host);
  void *keep_awake = flight_get_winit_host_power_keep_awake_capability(host);
  void *power_context = flight_create_power_context();
  const void *keep_awake_caps[] = {keep_awake};
  CHECK(device && wgpu && surface && app_cap && lifecycle && ingress && source && fullscreen &&
        fullscreen_target && shell_external);
  CHECK(power && keep_awake && power_context);
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  CHECK(verify_async_display_keep_awake(keep_awake));
  CHECK(flight_set_winit_host_display_keep_awake(keep_awake, true));
  CHECK(flight_is_power_keep_awake_active(keep_awake));
  CHECK(flight_set_winit_host_display_keep_awake(keep_awake, false));
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  flight_destroy_power_keep_awake(keep_awake_caps, 1, power_context);
  /* Read the host before pumping events or requesting any window changes. */
  void *probe = flight_create_app_window();
  void *window_focus = flight_get_winit_host_window_focus_capability(host);
  void *window_state = flight_get_winit_host_window_state_capability(host);
  void *window_fullscreen = flight_get_winit_host_window_fullscreen_capability(host);
  void *geometry = flight_get_winit_host_window_geometry_capability(host);
  CHECK(probe && window_focus && window_state && window_fullscreen && geometry);
  CHECK(flight_get_window_focus_state(window_focus, probe) >= 0);
  CHECK(flight_get_window_fullscreen_state(window_fullscreen, probe) == 0);
  CHECK(flight_get_window_maximized_state(window_state, probe) >= 0);
  CHECK(flight_get_window_minimized_state(window_state, probe) >= 0);
  CHECK(flight_get_window_screen_id(geometry, probe) >= 1.0);
  flight_free_app_window_ref(probe);
  struct fullscreen_completion entered = {false, false, 0};
  flight_request_app_window_fullscreen(fullscreen, fullscreen_target, complete_fullscreen,
                                       &entered);
  CHECK(entered.calls == 1 && entered.value && !entered.has_error);
  struct fullscreen_completion left = {false, false, 0};
  flight_exit_app_window_fullscreen(fullscreen, complete_fullscreen, &left);
  CHECK(left.calls == 1 && left.value && !left.has_error);
  flight_free_fullscreen_target_handle_ref(fullscreen_target);
  CHECK(verify_window_controls(host) == 0);
  struct surface_completion wrapped_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(wgpu, surface, NULL, complete_surface,
                                                &wrapped_surface);
  CHECK(wrapped_surface.calls == 1 && wrapped_surface.error == NULL &&
        wrapped_surface.value != NULL);
  flight_destroy_wgpu_surface(wgpu, wrapped_surface.value);
  flight_free_wgpu_surface_ref(wrapped_surface.value);
  void *screen = flight_create_wgpu_screen_render_target(wgpu, device, surface, NULL);
  CHECK(screen);
  flight_destroy_wgpu_screen_render_target(screen);
  flight_free_wgpu_screen_render_target(screen);

  void *target = flight_create_winit_host_render_target(host);
  CHECK(target);
  CHECK(target == flight_create_winit_host_render_target(host));

  void *state = flight_create_wgpu_render_state(device, NULL);
  CHECK(state);
  struct window_carriers window = {host, wgpu, device, surface, target, state};
  thrd_t thread;
  int denied = 1;
  CHECK(thrd_create(&thread, verify_foreign_thread, &window) == thrd_success);
  CHECK(thrd_join(thread, &denied) == thrd_success && denied == 0);

  void *app = flight_create_app_loop();
  void *input_manager = flight_create_input_manager();
  CHECK(app && input_manager);
  unsigned ticks = 0;
  struct input_observation input = {host, false, false, false};
  void *tick_connection =
      flight_connect_app_loop_on_render(app, render_tick, &ticks, NULL, 0, false, NULL);
  void *pointer_connection = flight_connect_input_manager_on_pointer_move(
      input_manager, pointer_moved, &input, NULL, 0, false, NULL);
  void *gamepad_connection = flight_connect_input_manager_on_gamepad_connect(
      input_manager, gamepad_connected, &input, NULL, 0, false, NULL);
  CHECK(tick_connection && pointer_connection && gamepad_connection);
  flight_attach_gamepad_input(ingress, input_manager, source, NULL);
  flight_attach_pointer_input(ingress, input_manager, source, NULL);
  flight_start_app_loop(app_cap, lifecycle, app, NULL);
  CHECK(!input.gamepad_connected);

  void *proxies = flight_create_wgpu_scene_2d_render_proxies();
  FlightNode *root = flight_create_scene2d_from_svg_document(
      "<svg xmlns='http://www.w3.org/2000/svg' width='64' height='48'>"
      "<rect x='2' y='2' width='28' height='24' fill='#ff0000'/></svg>",
      NULL, NULL);
  CHECK(proxies && root);
  flight_register_wgpu_standard_material(state);
  flight_register_standard_wgpu_texture_resolvers(state);
  flight_register_wgpu_scene2d_render_preset(state);

  CHECK(flight_read_winit_host_presented_frame(host, 1000u) == NULL);
  CHECK(!flight_enable_winit_host_screen_copy(NULL));
  CHECK(flight_enable_winit_host_screen_copy(host));
  bool presented = false;
  for (unsigned attempt = 0; attempt < 20; ++attempt) {
    CHECK(flight_pump_winit_host(host, NULL) == 0u);
    CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
    FlightWgpuRenderPassHandle *pass = flight_begin_wgpu_render_pass(state, target, NULL);
    CHECK(pass);
    CHECK(flight_render_wgpu_scene2d(pass, proxies, root, NULL));
    CHECK(flight_end_wgpu_render_pass(pass));
    flight_free_wgpu_render_pass_handle(pass);
    flight_submit_wgpu_frame(state);
    thrd_sleep(&delay, NULL);
    if (attempt == 0) {
      CHECK(flight_read_winit_host_presented_frame(host, 5000u) == NULL);
      CHECK(flight_enable_winit_host_presented_frame_capture(host));
      continue;
    }
    if (presents_red_pixel()) {
      presented = true;
      break;
    }
  }
  CHECK(presented && ticks > 0u);
  /* The read-back copy is the presented swap-chain image the screen sample just showed. */
  void *frame = flight_read_winit_host_presented_frame(host, 5000u);
  CHECK(frame != NULL);
  CHECK(flight_get_bitmap_pixel_rgb(frame, 8u, 8u) == 0xff0000u);
  flight_free_bitmap_ref(frame);

  CHECK(system("xdotool search --onlyvisible --name '^" TITLE
               "$' mousemove --window %1 24 20") == 0);
  for (unsigned attempt = 0; attempt < 20 && !input.moved; ++attempt) {
    CHECK(flight_pump_winit_host(host, NULL) == 0u);
    thrd_sleep(&delay, NULL);
  }
  CHECK(input.moved && input.reentry_refused && !input.gamepad_connected);

  flight_stop_app_loop(app);
  CHECK(!flight_get_app_loop_is_running(app));
  CHECK(flight_prepare_wgpu_scene_2d_render(state, proxies, root));
  FlightWgpuRenderPassHandle *open_pass = flight_begin_wgpu_render_pass(state, target, NULL);
  CHECK(open_pass);
  CHECK(flight_render_wgpu_scene2d(open_pass, proxies, root, NULL));
  CHECK(flight_destroy_winit_host(host));
  /* Host access is revoked while the acquired frame can still be retired. */
  CHECK(flight_get_winit_host_power_capabilities(host) == NULL);
  CHECK(flight_get_winit_host_power_keep_awake_capability(host) == NULL);
  CHECK(!flight_set_winit_host_display_keep_awake(keep_awake, true));
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  flight_destroy_power_keep_awake(keep_awake_caps, 1, power_context);
  flight_free_power_context(power_context);
  CHECK(flight_create_winit_host_surface(host) == NULL);
  CHECK(flight_get_winit_host_wgpu_device(host) == NULL);
  CHECK(flight_end_wgpu_render_pass(open_pass));
  CHECK(!flight_end_wgpu_render_pass(open_pass));
  flight_free_wgpu_render_pass_handle(open_pass);

  CHECK(!flight_destroy_winit_host(host));
  CHECK(flight_pump_winit_host(host, NULL) == 2u);
  CHECK(flight_get_winit_host_wgpu_capability(host) == NULL);
  CHECK(flight_get_winit_host_wgpu_device(host) == NULL);
  CHECK(flight_create_winit_host_surface(host) == NULL);
  CHECK(flight_create_winit_host_render_target(host) == NULL);
  CHECK(flight_get_winit_host_app_loop_capability(host) == NULL);
  CHECK(flight_get_winit_host_message_dialog(host) == NULL);
  CHECK(flight_get_winit_host_app_path_capability(host) == NULL);
  CHECK(flight_get_winit_host_app_locale_capability(host) == NULL);
  CHECK(!flight_set_winit_host_cursor(host, "pointer"));
  CHECK(flight_get_winit_host_element_fullscreen_capability(host) == NULL);
  CHECK(flight_get_winit_host_fullscreen_target(host) == NULL);
  CHECK(flight_get_winit_host_shell_external_capability(host) == NULL);
  CHECK(flight_get_winit_host_lifecycle_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_ingress_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_source(host) == NULL);
  CHECK(flight_get_winit_host_window_attention_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_pointer_lock_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_target(host) == NULL);
  CHECK(flight_get_winit_host_screen_display_mode_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_text_input_capability(host) == NULL);
  CHECK(flight_get_winit_host_input_cursor_position_capability(host) == NULL);
  CHECK(flight_get_winit_host_adapter_name(host) == NULL);
  CHECK(flight_get_winit_host_surface_alpha_mode(host) == NULL);
  CHECK(flight_get_winit_host_adapter_backend(host) == NULL);
  CHECK(!flight_is_winit_host_software_adapter(host));
  CHECK(!flight_enable_winit_host_screen_copy(host));
  CHECK(!flight_enable_winit_host_presented_frame_capture(host));
  CHECK(flight_read_winit_host_presented_frame(host, 0u) == NULL);
  struct surface_completion stale_surface = {NULL, NULL, 0};
  flight_create_wgpu_surface_from_native_handle(wgpu, surface, NULL, complete_surface,
                                                &stale_surface);
  CHECK(stale_surface.calls == 1 && stale_surface.value == NULL && stale_surface.error != NULL);
  flight_free_string(stale_surface.error);
  CHECK(flight_create_wgpu_screen_render_target(wgpu, device, surface, NULL) == NULL);
  CHECK(flight_create_wgpu_render_state(device, NULL) == NULL);
  CHECK(flight_begin_wgpu_render_pass(state, target, NULL) == NULL);
  CHECK(!flight_is_app_active(lifecycle));
  flight_start_app_loop(app_cap, lifecycle, app, NULL);
  CHECK(!flight_get_app_loop_is_running(app));
  flight_attach_pointer_input(ingress, input_manager, source, NULL);
  flight_detach_pointer_input(input_manager, source);

  flight_free_signal_connection(pointer_connection);
  flight_free_signal_connection(gamepad_connection);
  flight_free_signal_connection(tick_connection);
  flight_free_input_manager_ref(input_manager);
  flight_free_app_loop_ref(app);
  flight_destroy_wgpu_render_state(state, proxies);
  flight_free_wgpu_scene_2d_render_proxies(proxies);
  flight_free_wgpu_render_state(state);
  flight_free_node(root);
  puts("flight-ffi wgpu window: ok");
  return 0;
}
