/* Strict C window controls on a real SDL window. The host mints one resize, fullscreen and
 * pointer-lock target naming its own window. A resize the window reports reaches the app window
 * attached to the resize target. Element fullscreen and pointer lock settle on the pump that
 * applies them, from SDL's own window state: with a window manager to carry it out the window
 * covers the screen while fullscreen and returns to its size afterwards, and relative mouse mode
 * is on while the pointer is locked. A
 * target the host did not mint is refused without touching the window, and a request still
 * queued when the host is destroyed settles false. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <threads.h>

#include "flight_ffi.h"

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
};

static void on_shown(void *ctx) {
  struct visibility_counts *counts = ctx;
  counts->shown++;
}

static void on_hidden(void *ctx) {
  struct visibility_counts *counts = ctx;
  counts->hidden++;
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
  void *attention = flight_get_sdl_host_window_attention_capability(host);
  void *visibility = flight_get_sdl_host_window_visibility_capability(host);
  const void *power = flight_get_sdl_host_power_capabilities(host);
  const void *keep_awake = flight_get_sdl_host_power_keep_awake_capability(host);
  void *fullscreen = flight_get_sdl_host_element_fullscreen_capability(host);
  void *input_drop_file = flight_get_sdl_host_input_drop_file_capability(host);
  void *input_focus = flight_get_sdl_host_input_focus_capability(host);
  void *input_source = flight_get_sdl_host_input_source(host);
  void *input_text = flight_get_sdl_host_input_text_input_capability(host);
  void *pointer_lock = flight_get_sdl_host_input_pointer_lock_capability(host);
  void *resize_target = flight_get_sdl_host_window_resize_target(host);
  void *fullscreen_target = flight_get_sdl_host_fullscreen_target(host);
  void *lock_target = flight_get_sdl_host_pointer_lock_target(host);
  CHECK(geometry != NULL && attention != NULL && visibility != NULL && fullscreen != NULL);
  CHECK(power != NULL && keep_awake != NULL);
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  CHECK(input_drop_file != NULL);
  CHECK(input_focus != NULL && input_source != NULL && input_text != NULL && pointer_lock != NULL);
  CHECK(resize_target != NULL && fullscreen_target != NULL && lock_target != NULL);

  /* A resize the window reports reaches the app window through the host's resize target. */
  void *win = flight_create_app_window();
  struct visibility_counts visibility_counts = {0};
  void *shown = flight_connect_app_window_on_activate(
      win, on_shown, &visibility_counts, NULL, 0, false, NULL);
  void *hidden = flight_connect_app_window_on_deactivate(
      win, on_hidden, &visibility_counts, NULL, 0, false, NULL);
  CHECK(shown != NULL && hidden != NULL);
  flight_attach_window_visibility(visibility, win);
  flight_hide_window(visibility, win);
  CHECK(pump_until_called(host, &visibility_counts.hidden));
  flight_show_window(visibility, win);
  CHECK(pump_until_called(host, &visibility_counts.shown));
  CHECK(visibility_counts.hidden == 1 && visibility_counts.shown == 1);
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

  /* Fullscreen settles once, on the pump that applies it, and reports whether the window reached
   * fullscreen. On X11 a window manager carries fullscreen out; with one running the window then
   * covers the screen, and without one it keeps its size and the request settles false. */
  struct settled entered = {0};
  flight_request_app_window_fullscreen(fullscreen, fullscreen_target, on_settled, &entered);
  CHECK(entered.calls == 0);
  CHECK(pump_until_called(host, &entered.calls));
  CHECK(entered.calls == 1 && !entered.has_error);
  CHECK(entered.value == window_manager);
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

  /* Pointer lock refuses a target this host did not mint, before any pump. */
  void *state = flight_create_app_pointer_lock_state();
  void *foreign = flight_create_input_target_handle();
  struct outcome refused = {0};
  flight_lock_app_input_pointer(state, pointer_lock, foreign, on_lock, &refused);
  CHECK(refused.calls == 1 && refused.reason == TARGET_NOT_FOUND && !refused.has_error);
  flight_free_input_target_handle_ref(foreign);

  struct outcome locked = {0};
  flight_lock_app_input_pointer(state, pointer_lock, lock_target, on_lock, &locked);
  CHECK(locked.calls == 0);
  CHECK(pump_until_called(host, &locked.calls));
  CHECK(locked.calls == 1 && locked.reason == REQUEST_OK && !locked.has_error);

  struct outcome released = {0};
  flight_exit_app_input_pointer_lock(state, pointer_lock, on_exit, &released);
  CHECK(pump_until_called(host, &released.calls));
  CHECK(released.calls == 1 && released.reason == EXIT_OK && !released.has_error);

  /* A request still queued when the host is destroyed settles false, exactly once. */
  struct settled orphaned = {0};
  flight_request_app_window_fullscreen(fullscreen, fullscreen_target, on_settled, &orphaned);
  CHECK(orphaned.calls == 0);
  flight_detach_window_drop_file(win);
  flight_detach_window_focus(win);
  flight_detach_window_resize(win);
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
  CHECK(!flight_is_power_keep_awake_active(keep_awake));
  flight_destroy_power_keep_awake(keep_awake_caps, 1, power_context);
  flight_free_power_context(power_context);
  CHECK(orphaned.calls == 1 && !orphaned.value && !orphaned.has_error);
  flight_disconnect_signal_connection(shown);
  flight_disconnect_signal_connection(hidden);
  flight_free_signal_connection(shown);
  flight_free_signal_connection(hidden);
  flight_dispose_app_window(win);
  flight_free_app_window_ref(win);

  printf("flight-ffi SDL window controls: ok\n");
  return 0;
}
