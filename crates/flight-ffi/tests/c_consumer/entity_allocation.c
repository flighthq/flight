/* The value-generic entity helpers from C through their concrete instantiations on AnimationTrack:
 * flight_create_animation_track allocates through allocateEntity, and flight_clone_animation_track
 * copies through cloneEntity into an independent entity. The entity runtime guards are driven from
 * C: mode, reporter install, replacement and release, and the explain diagnostics for each slot.
 * No C-reachable path reports a runtime write (Rust cannot intercept field writes, and
 * createGuardedEntity returns its entity unchanged), so creating and cloning under guards reports
 * nothing. A slot discriminant that names no variant is refused with NULL. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi entity allocation: FAILED %s\n", what);
    failures += 1;
  }
}

static bool times_are(void *track, const double *expected, size_t count) {
  double times[8] = {0};
  size_t length = SIZE_MAX;
  if (!flight_get_animation_track_times(track, times, 8, &length) || length != count) {
    return false;
  }
  return count == 0 || memcmp(times, expected, count * sizeof(double)) == 0;
}

struct reporter {
  int reports;
  int releases;
};

static void report(void *context, uint32_t slot) {
  (void)slot;
  ((struct reporter *)context)->reports += 1;
}

static void release_reporter(void *context) {
  ((struct reporter *)context)->releases += 1;
}

static bool explanation_names(uint32_t slot, const char *word) {
  void *explanation = flight_explain_entity_runtime_write(slot);
  char *message = flight_get_entity_runtime_write_explanation_message(explanation);
  bool ok = explanation != NULL &&
            flight_get_entity_runtime_write_explanation_slot(explanation) == slot &&
            message != NULL && strstr(message, word) != NULL;
  flight_free_string(message);
  flight_free_entity_runtime_write_explanation(explanation);
  return ok;
}

int main(void) {
  /* allocateEntity through create: a fresh track with its initialized defaults. */
  void *track = flight_create_animation_track();
  check(track != NULL, "a track is allocated");
  check(flight_get_animation_track_components(track) == 1 &&
            !flight_get_animation_track_quaternion(track) && times_are(track, NULL, 0),
        "a fresh track carries its initialized defaults");
  void *other = flight_create_animation_track();
  check(other != NULL && other != track, "each create allocates its own track");
  flight_free_animation_track(other);

  /* cloneEntity through clone: the copy carries every field and is independent afterwards. */
  const double keys[] = {0.0, 0.5, 1.0};
  const double values[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  check(flight_set_animation_track_times(track, (void *)keys, 3), "the source takes times");
  check(flight_set_animation_track_values(track, (void *)values, 6), "the source takes values");
  flight_set_animation_track_components(track, 2);
  void *copy = flight_clone_animation_track(track);
  check(copy != NULL && copy != track, "a clone is a new track");
  check(times_are(copy, keys, 3) && flight_get_animation_track_components(copy) == 2 &&
            flight_get_animation_track_interpolation(copy) ==
                flight_get_animation_track_interpolation(track),
        "the clone copies the source's fields");

  const double moved[] = {0.0, 2.0};
  check(flight_set_animation_track_times(track, (void *)moved, 2),
        "the source changes after the clone");
  flight_set_animation_track_components(track, 3);
  check(times_are(copy, keys, 3) && flight_get_animation_track_components(copy) == 2,
        "a change to the source leaves the clone unchanged");
  check(flight_set_animation_track_times(copy, NULL, 0), "the clone changes on its own");
  check(times_are(track, moved, 2) && times_are(copy, NULL, 0),
        "a change to the clone leaves the source unchanged");
  flight_free_animation_track(track);
  check(times_are(copy, NULL, 0) && flight_get_animation_track_components(copy) == 2,
        "the clone outlives its source");
  check(flight_clone_animation_track(NULL) == NULL, "a NULL track clones to NULL");

  /* Entity runtime guards driven from C. */
  check(!flight_are_entity_runtime_guards_enabled(), "guards start disabled");
  struct reporter first = {0};
  flight_enable_entity_runtime_guards_with(report, &first, release_reporter);
  check(flight_are_entity_runtime_guards_enabled(), "enabling with a reporter turns guards on");
  void *guarded = flight_create_animation_track();
  void *guarded_copy = flight_clone_animation_track(guarded);
  check(flight_set_animation_track_times(guarded_copy, (void *)keys, 3),
        "a guarded clone takes writes");
  flight_free_animation_track(guarded_copy);
  flight_free_animation_track(guarded);
  check(first.reports == 0,
        "creating, cloning and writing through the API reports no runtime write");

  struct reporter second = {0};
  flight_enable_entity_runtime_guards_with(report, &second, release_reporter);
  check(first.releases == 1 && second.releases == 0,
        "a replacing reporter releases the previous one once");
  flight_enable_entity_runtime_guards_with(NULL, &first, release_reporter);
  check(first.releases == 1 && second.releases == 0, "a NULL reporter function changes nothing");
  flight_disable_entity_runtime_guards();
  check(!flight_are_entity_runtime_guards_enabled() && second.releases == 1,
        "disabling turns guards off and releases the reporter once");
  flight_disable_entity_runtime_guards();
  check(second.releases == 1, "a second disable releases nothing");

  flight_set_entity_runtime_guard_mode(true);
  check(flight_are_entity_runtime_guards_enabled(), "the guard mode seam turns guards on alone");
  flight_set_entity_runtime_guard_mode(false);
  check(!flight_are_entity_runtime_guards_enabled(), "the guard mode seam turns guards off");

  /* The explain diagnostics name the helper each guarded slot bypassed. */
  check(explanation_names(flight_get_entity_runtime_write_slot_binding_slot(), "binding"),
        "a binding-slot write is explained");
  check(explanation_names(flight_get_entity_runtime_write_slot_runtime_slot(), "runtime slot"),
        "a runtime-slot write is explained");

  /* A slot discriminant that names no variant is refused with NULL instead of aborting. */
  check(flight_explain_entity_runtime_write(2) == NULL,
        "the slot past the last variant is refused");
  check(flight_explain_entity_runtime_write(UINT32_MAX) == NULL, "UINT32_MAX is refused");

  flight_free_animation_track(copy);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi entity allocation: ok\n");
  return 0;
}
