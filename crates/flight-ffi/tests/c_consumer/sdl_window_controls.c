/* Strict C window controls on a real SDL window. The host mints one resize, fullscreen and
 * pointer-lock target naming its own window. A resize the window reports reaches the app window
 * attached to the resize target. Element fullscreen and pointer lock settle on the pump that
 * applies them, from SDL's own window state: a window that reached fullscreen covers the screen
 * and returns to its size afterwards, whether or not a window manager carried it out. Pointer lock
 * requested on the creator thread settles in the call, before any pump. A
 * target the host did not mint is refused without touching the window, and a request still
 * queued when the host is destroyed settles false. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <threads.h>

#include "flight_ffi.h"
#include "power_keep_awake.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

/* InputPointerLockRequestReason and InputPointerLockExitReason, in declaration order. */
enum { REQUEST_OK, REQUEST_API_UNAVAILABLE, REQUEST_DENIED, REQUEST_FAILED, TARGET_NOT_FOUND };
enum { EXIT_OK, EXIT_API_UNAVAILABLE, EXIT_FAILED };

struct settled {
  int calls;
  bool value;
  bool has_error;
};

struct outcome {
  int calls;
  uint32_t reason;
  bool has_error;
};

struct visibility_counts {
  int shown;
  int hidden;
  int exposed;
};

static void on_shown(void *ctx) {
  struct visibility_counts *counts = ctx;
  counts->shown++;
}

static void on_hidden(void *ctx) {
  struct visibility_counts *counts = ctx;
  counts->hidden++;
}

static void on_exposed(void *ctx) {
  struct visibility_counts *counts = ctx;
  counts->exposed++;
}

static void on_settled(void *ctx, bool value, char *error) {
  struct settled *settled = ctx;
  settled->calls++;
  settled->value = value;
  settled->has_error = error != NULL;
  flight_free_string(error);
}

static void on_lock(void *ctx, void *value, char *error) {
  struct outcome *outcome = ctx;
  outcome->calls++;
  outcome->has_error = error != NULL;
  outcome->reason = value != NULL ? flight_get_input_pointer_lock_request_outcome_reason(value) : 99;
  flight_free_input_pointer_lock_request_outcome(value);
  flight_free_string(error);
}

static void on_exit(void *ctx, void *value, char *error) {
  struct outcome *outcome = ctx;
  outcome->calls++;
  outcome->has_error = error != NULL;
  outcome->reason = value != NULL ? flight_get_input_pointer_lock_exit_outcome_reason(value) : 99;
  flight_free_input_pointer_lock_exit_outcome(value);
  flight_free_string(error);
}

static void pause_briefly(void) {
  struct timespec delay = {0, 10 * 1000 * 1000};
  thrd_sleep(&delay, NULL);
}

/* Pumps until `*calls` becomes nonzero, for at most about two seconds. */
static bool pump_until_called(FlightSdlGlHost *host, const int *calls) {
  for (int pumps = 0; *calls == 0 && pumps < 200; pumps++) {
    if (flight_pump_sdl_host(host, NULL) != 0) {
      return false;
    }
    pause_briefly();
  }
  return *calls != 0;
}

static float bounds_width(void *geometry, void *win) {
  void *bounds = flight_create_window_bounds();
  flight_get_window_bounds(bounds, geometry, win);
  float width = flight_get_window_bounds_width(bounds);
  flight_free_window_bounds(bounds);
  return width;
}

int main(int argc, char **argv) {
  /* --window-manager: a window manager runs on the display, so fullscreen must take effect. */
  bool window_manager = argc > 1 && strcmp(argv[1], "--window-manager") == 0;
  void *options = flight_create_sdl_host_options("flight-ffi SDL window controls", 160.0, 120.0, true);
  CHECK(options != NULL);
  FlightSdlGlHost *host = flight_create_sdl_host(options);
  flight_free_sdl_host_options(options);
  if (host == NULL) {
    char *reason = flight_explain_sdl_host_failure();
    fprintf(stderr, "SDL host creation: %s\n", reason == NULL ? "unknown error" : reason);
    flight_free_string(reason);
    return 1;
  }
  void *geometry = flight_get_sdl_host_window_geometry_capability(host);
  void *appearance = flight_get_sdl_host_window_appearance_capability(host);
  void *attention = flight_get_sdl_host_window_attention_capability(host);
  void *window_fullscreen = flight_get_sdl_host_window_fullscreen_capability(host);
  void *window_state = flight_get_sdl_host_window_state_capability(host);
  void *visibility = flight_get_sdl_host_window_visibility_capability(host);
  void *screen_display_mode = flight_get_sdl_host_screen_display_mode_capability(host);
  void *screen_query = flight_get_sdl_host_screen_query_capability(host);
  const void *power = flight_get_sdl_host_power_capabilities(host);
  void *keep_awake = flight_get_sdl_host_power_keep_awake_capability(host);
  void *fullscreen = flight_get_sdl_host_element_fullscreen_capability(host);
  void *input_drop_file = flight_get_sdl_host_input_drop_file_capability(host);
  void *input_focus = flight_get_sdl_host_input_focus_capability(host);
  void *input_source = flight_get_sdl_host_input_source(host);
  void *input_text = flight_get_sdl_host_input_text_input_capability(host);
  void *pointer_lock = flight_get_sdl_host_input_pointer_lock_capability(host);
  void *resize_target = flight_get_sdl_host_window_resize_target(host);
  void *fullscreen_target = flight_get_sdl_host_fullscreen_target(host);
  void *lock_target = flight_get_sdl_host_pointer_lock_target(host);
  CHECK(geometry != NULL && appearance != NULL && attention != NULL && fullscreen != NULL);
  CHECK(window_fullscreen != NULL && window_state != NULL && visibility != NULL);
  CHECK(screen_display_mode != NULL && screen_query != NULL);
  CHECK(power != NULL && keep_awake != NULL);
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  CHECK(verify_async_display_keep_awake(keep_awake));
  CHECK(flight_set_sdl_host_display_keep_awake(keep_awake, true));
  CHECK(flight_is_power_keep_awake_active(keep_awake));
  CHECK(flight_set_sdl_host_display_keep_awake(keep_awake, false));
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  CHECK(input_drop_file != NULL);
  CHECK(input_focus != NULL && input_source != NULL && input_text != NULL && pointer_lock != NULL);
  CHECK(resize_target != NULL && fullscreen_target != NULL && lock_target != NULL);

  /* A resize the window reports reaches the app window through the host's resize target. */
  void *win = flight_create_app_window();
  void *window_focus = flight_get_sdl_host_window_focus_capability(host);
  CHECK(win && window_focus);
  CHECK(flight_get_window_focus_state(window_focus, win) >= 0);
  CHECK(flight_get_window_fullscreen_state(window_fullscreen, win) == 0);
  CHECK(flight_get_window_minimized_state(window_state, win) == 0);
  CHECK(flight_get_window_maximized_state(window_state, win) == 0);
  CHECK(flight_get_window_screen_id(geometry, win) >= 1.0);
  char *reset = flight_explain_sdl_host_gl_reset_detection(host);
  CHECK(reset && (strstr(reset, "enabled") || strstr(reset, "unavailable")));
  flight_free_string(reset);
  const uint8_t icon[] = {255, 0, 0, 128};
  CHECK(!flight_set_window_icon_pixels(appearance, win, 1, 1, (void *)icon, 3));
  CHECK(flight_set_window_icon_pixels(appearance, win, 1, 1, (void *)icon, sizeof(icon)));
  CHECK(flight_pump_sdl_host(host, NULL) == 0);

  /* Strict C discovers the primary screen and enumerates the exact modes accepted by exclusive
   * fullscreen through a caller-owned list. Headless displays may expose no modes. Where one is
   * available, invalid screen ids are refused, a listed mode is accepted, and ordinary fullscreen
   * false leaves exclusive mode. */
  void *primary_screen = flight_create_screen_info();
  void *screen_modes = flight_create_screen_mode_list();
  CHECK(primary_screen != NULL && screen_modes != NULL);
  flight_get_primary_screen(primary_screen, screen_query);
  double primary_screen_id = flight_get_screen_info_id(primary_screen);
  CHECK(primary_screen_id >= 1.0);
  bool has_screen_modes =
      flight_get_screen_display_modes(screen_modes, screen_display_mode, primary_screen_id);
  size_t screen_mode_count = flight_get_screen_mode_list_length(screen_modes);
  CHECK(has_screen_modes == (screen_mode_count > 0));
  if (has_screen_modes) {
    void *screen_mode = flight_get_screen_mode_list_item(screen_modes, 0);
    CHECK(screen_mode != NULL);
    void *closest = flight_get_screen_closest_display_mode(
        screen_modes, flight_get_screen_mode_width(screen_mode),
        flight_get_screen_mode_height(screen_mode), flight_get_screen_mode_refresh_rate(screen_mode));
    CHECK(closest && flight_get_screen_mode_width(closest) == flight_get_screen_mode_width(screen_mode));
    flight_free_screen_mode(closest);
    CHECK(!flight_set_window_exclusive_fullscreen(
        window_fullscreen, win, -1.0, screen_mode));
    CHECK(flight_set_window_exclusive_fullscreen(
        window_fullscreen, win, primary_screen_id, screen_mode));
    flight_set_window_fullscreen(window_fullscreen, win, false);
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
  }
  flight_free_screen_mode_list(screen_modes);
  flight_free_screen_info(primary_screen);

  struct visibility_counts visibility_counts = {0};
  void *shown = flight_connect_app_window_on_activate(
      win, on_shown, &visibility_counts, NULL, 0, false, NULL);
  void *hidden = flight_connect_app_window_on_deactivate(
      win, on_hidden, &visibility_counts, NULL, 0, false, NULL);
  void *exposed = flight_connect_app_window_on_expose(
      win, on_exposed, &visibility_counts, NULL, 0, false, NULL);
  CHECK(shown != NULL && hidden != NULL && exposed != NULL);
  flight_attach_window_visibility(visibility, win);
  flight_attach_window_expose(visibility, win);
  flight_hide_window(visibility, win);
  CHECK(pump_until_called(host, &visibility_counts.hidden));
  visibility_counts.exposed = 0;
  flight_show_window(visibility, win);
  CHECK(pump_until_called(host, &visibility_counts.shown));
  CHECK(visibility_counts.hidden == 1 && visibility_counts.shown == 1);
  /* Mapping the window again makes the X server expose its content. */
  CHECK(pump_until_called(host, &visibility_counts.exposed));
  flight_detach_window_expose(win);
  flight_flash_window_frame(attention, win);
  flight_request_window_attention(attention, win, true);
  flight_request_window_attention(attention, win, false);
  flight_attach_window_drop_file(input_drop_file, win, lock_target);
  flight_attach_window_focus(input_focus, win, lock_target);
  flight_attach_window_resize(geometry, win, resize_target);
  void *input_area = flight_create_input_text_candidate_rectangle();
  CHECK(input_area != NULL);
  flight_set_input_text_candidate_rectangle_height(input_area, 18.0f);
  flight_set_input_text_candidate_rectangle_width(input_area, 64.0f);
  flight_set_input_text_candidate_rectangle_x(input_area, 12.0f);
  flight_set_input_text_candidate_rectangle_y(input_area, 34.0f);
  CHECK(flight_set_input_text_candidate_rectangle(input_text, input_source, input_area));
  flight_free_input_text_candidate_rectangle(input_area);
  flight_set_window_size(geometry, win, 200.0f, 150.0f);
  for (int pumps = 0; flight_get_app_window_width(win) != 200.0f && pumps < 200; pumps++) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    pause_briefly();
  }
  CHECK(flight_get_app_window_width(win) == 200.0f && flight_get_app_window_height(win) == 150.0f);
  flight_attach_window_state(window_state, win);
  if (window_manager) {
    flight_maximize_window(window_state, win);
    for (int pumps = 0; !flight_get_app_window_maximized(win) && pumps < 200; pumps++) {
      CHECK(flight_pump_sdl_host(host, NULL) == 0);
      pause_briefly();
    }
    CHECK(flight_get_app_window_maximized(win) && !flight_get_app_window_minimized(win));
    flight_restore_window(window_state, win);
    for (int pumps = 0; flight_get_app_window_maximized(win) && pumps < 200; pumps++) {
      CHECK(flight_pump_sdl_host(host, NULL) == 0);
      pause_briefly();
    }
    CHECK(!flight_get_app_window_maximized(win) && !flight_get_app_window_minimized(win));
    flight_minimize_window(window_state, win);
    for (int pumps = 0; !flight_get_app_window_minimized(win) && pumps < 200; pumps++) {
      CHECK(flight_pump_sdl_host(host, NULL) == 0);
      pause_briefly();
    }
    CHECK(flight_get_app_window_minimized(win) && !flight_get_app_window_maximized(win));
    flight_restore_window(window_state, win);
    for (int pumps = 0; flight_get_app_window_minimized(win) && pumps < 200; pumps++) {
      CHECK(flight_pump_sdl_host(host, NULL) == 0);
      pause_briefly();
    }
    CHECK(!flight_get_app_window_minimized(win) && !flight_get_app_window_maximized(win));
  }

  /* Fullscreen settles once, on the pump that applies it, and reports what SDL's own window state
   * reached: a window that went fullscreen covers the screen, and one that did not keeps its size.
   * Whether X11 carries fullscreen out depends on the display (a window manager, or SDL's own
   * handling on a bare server), so the proof checks that the outcome and the window agree rather
   * than which outcome the display chose. */
  struct settled entered = {0};
  flight_request_app_window_fullscreen(fullscreen, fullscreen_target, on_settled, &entered);
  CHECK(entered.calls == 0);
  CHECK(pump_until_called(host, &entered.calls));
  CHECK(entered.calls == 1 && !entered.has_error);
  for (int pumps = 0; pumps < 20; pumps++) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    pause_briefly();
  }
  CHECK(bounds_width(geometry, win) == (entered.value ? 1280.0f : 200.0f));

  /* Leaving fullscreen reports that the window is no longer fullscreen and restores its size. */
  struct settled left = {0};
  flight_exit_app_window_fullscreen(fullscreen, on_settled, &left);
  CHECK(pump_until_called(host, &left.calls));
  CHECK(left.calls == 1 && left.value && !left.has_error);
  for (int pumps = 0; bounds_width(geometry, win) != 200.0f && pumps < 200; pumps++) {
    CHECK(flight_pump_sdl_host(host, NULL) == 0);
    pause_briefly();
  }
  CHECK(bounds_width(geometry, win) == 200.0f);

  /* On the creator thread a lock or release is applied in the request call: the outcome is ready to
   * poll before any pump, it stays outstanding until poll collects it, and a second request is
   * refused while it is unread. */
  CHECK(flight_poll_sdl_host_pointer_lock(host) == -2);
  CHECK(!flight_is_sdl_host_pointer_lock_pending(host));
  for (int enabled = 1; enabled >= 0; --enabled) {
    CHECK(flight_request_sdl_host_pointer_lock(host, enabled != 0));
    CHECK(flight_is_sdl_host_pointer_lock_pending(host));
    CHECK(!flight_request_sdl_host_pointer_lock(host, false));
    CHECK(flight_is_sdl_host_pointer_lock_pending(host));
    CHECK(flight_poll_sdl_host_pointer_lock(host) == 0);
    CHECK(!flight_is_sdl_host_pointer_lock_pending(host));
    CHECK(flight_poll_sdl_host_pointer_lock(host) == -2);
  }

  /* Pointer lock refuses a target this host did not mint, before any pump. */
  void *state = flight_create_app_pointer_lock_state();
  void *foreign = flight_create_input_target_handle();
  struct outcome refused = {0};
  flight_lock_app_input_pointer(state, pointer_lock, foreign, on_lock, &refused);
  CHECK(refused.calls == 1 && refused.reason == TARGET_NOT_FOUND && !refused.has_error);
  flight_free_input_target_handle_ref(foreign);

  /* On the creator thread the host's own target locks and releases in the call: each callback has
   * run before any pump, exactly once. */
  struct outcome locked = {0};
  flight_lock_app_input_pointer(state, pointer_lock, lock_target, on_lock, &locked);
  CHECK(locked.calls == 1 && locked.reason == REQUEST_OK && !locked.has_error);

  struct outcome released = {0};
  flight_exit_app_input_pointer_lock(state, pointer_lock, on_exit, &released);
  CHECK(released.calls == 1 && released.reason == EXIT_OK && !released.has_error);
  CHECK(flight_pump_sdl_host(host, NULL) == 0);
  CHECK(locked.calls == 1 && released.calls == 1);

  /* A request still queued when the host is destroyed settles false, exactly once. */
  struct settled orphaned = {0};
  flight_request_app_window_fullscreen(fullscreen, fullscreen_target, on_settled, &orphaned);
  CHECK(orphaned.calls == 0);
  flight_detach_window_drop_file(win);
  flight_detach_window_focus(win);
  flight_detach_window_resize(win);
  flight_detach_window_state(win);
  flight_free_app_pointer_lock_state_ref(state);
  flight_free_window_resize_target_handle_ref(resize_target);
  flight_free_fullscreen_target_handle_ref(fullscreen_target);
  flight_free_input_target_handle_ref(lock_target);
  void *power_context = flight_create_power_context();
  const void *keep_awake_caps[] = {keep_awake};
  CHECK(power_context != NULL);
  flight_destroy_power_keep_awake(keep_awake_caps, 1, power_context);
  flight_destroy_sdl_host(host);
  CHECK(flight_get_sdl_host_power_keep_awake_capability(host) == NULL);
  CHECK(!flight_set_sdl_host_display_keep_awake(keep_awake, true));
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  flight_destroy_power_keep_awake(keep_awake_caps, 1, power_context);
  flight_free_power_context(power_context);
  CHECK(orphaned.calls == 1 && !orphaned.value && !orphaned.has_error);
  flight_disconnect_signal_connection(shown);
  flight_disconnect_signal_connection(hidden);
  flight_disconnect_signal_connection(exposed);
  flight_free_signal_connection(shown);
  flight_free_signal_connection(hidden);
  flight_free_signal_connection(exposed);
  flight_dispose_app_window(win);
  flight_free_app_window_ref(win);

  printf("flight-ffi SDL window controls: ok\n");
  return 0;
}
