/* Strict-C proof for the generic tween handle functions instantiated at the timer tween: a C
 * program creates a manager and a timer tween it owns, drives it through seek, progress, pause,
 * resume, restart, complete and stop, and releases both handles. The manager keeps its own share of
 * the tween, so freeing the C handle first and the manager after is clean under the sanitizers. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi timer tween instantiation: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float value, float expected) {
  float delta = value - expected;
  return delta < 1e-5f && delta > -1e-5f;
}

int main(void) {
  void *manager = flight_create_tween_manager(NULL);
  check(manager != NULL, "manager is created");
  void *tween = flight_create_tween_timer(manager, 2.0, NULL);
  check(tween != NULL, "timer tween is created");
  check(near(flight_get_timer_tween_progress(tween), 0.0f), "a fresh timer has no progress");

  flight_seek_timer_tween(tween, 0.5);
  check(near(flight_get_timer_tween_progress(tween), 0.25f), "seek moves progress linearly");

  flight_set_timer_tween_progress(tween, 0.5f);
  check(near(flight_get_timer_tween_progress(tween), 0.5f), "set progress lands where it was set");

  flight_pause_timer_tween(tween);
  flight_update_tweens(manager, 0.5);
  check(near(flight_get_timer_tween_progress(tween), 0.5f), "a paused timer ignores updates");

  flight_resume_timer_tween(tween);
  flight_update_tweens(manager, 0.5);
  check(near(flight_get_timer_tween_progress(tween), 0.75f), "a resumed timer advances");

  flight_restart_timer_tween(tween, true);
  check(near(flight_get_timer_tween_progress(tween), 0.0f), "restart rewinds the timer");

  flight_complete_timer_tween(tween);
  check(near(flight_get_timer_tween_progress(tween), 1.0f), "complete finishes the timer");

  void *second = flight_create_tween_timer(manager, 1.0, NULL);
  void *options = flight_create_stop_tween_options();
  check(flight_set_stop_tween_options_complete(options, false), "stop options accept complete");
  flight_seek_timer_tween(second, 0.25);
  flight_stop_timer_tween(second, options);
  check(near(flight_get_timer_tween_progress(second), 1.0f), "a stopped timer reads complete");
  flight_stop_timer_tween(tween, NULL);
  flight_free_stop_tween_options(options);

  flight_free_timer_target_tween(second);
  flight_free_timer_target_tween(tween);
  flight_update_tweens(manager, 1.0);
  flight_free_tween_manager(manager);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi timer tween instantiation: ok\n");
  return 0;
}
