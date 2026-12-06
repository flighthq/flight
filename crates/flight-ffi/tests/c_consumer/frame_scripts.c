// A C caller builds context-carrying frame scripts and attaches them to a movie clip and to its
// timeline, which keep their own share. Seeking runs the script on its frame with the clip as
// target, outside any timeline lock, so the script may query the clip. Replacing, removing or
// clearing a script releases its context exactly once, and dropping the last timeline handle
// releases the scripts it still holds. A caller-built
// Physics2D contact validates until one of its fields is corrupted.

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

struct script {
  int calls;
  int releases;
  int32_t last_frame;
  int32_t clip_frame;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "frame scripts: %s\n", message);
  }
  return condition;
}

static void on_frame(void *ctx, const FlightNode *target, int32_t frame) {
  struct script *script = ctx;
  script->calls++;
  script->last_frame = frame;
  script->clip_frame = target != NULL ? flight_get_movie_clip_current_frame(target) : -1;
}

static void on_release(void *ctx) { ((struct script *)ctx)->releases++; }

// Attaches a new script through the clip or its timeline and drops the caller's share at once.
static void attach(FlightNode *clip, void *timeline, void *frame, struct script *script) {
  void *handle = flight_create_frame_script(on_frame, script, on_release);
  if (timeline != NULL) {
    flight_add_timeline_frame_script(timeline, frame, handle);
  } else {
    flight_add_movie_clip_frame_script(clip, frame, handle);
  }
  flight_free_frame_script(handle);
}

static void seek(FlightNode *clip, int32_t frame) {
  void *arg = flight_create_timeline_frame_arg_from_frame(frame);
  flight_goto_and_stop_movie_clip(clip, arg);
  flight_free_timeline_frame_arg(arg);
}

static bool check_frame_scripts(void) {
  bool ok = true;
  void *options = flight_create_timeline_source_options();
  flight_set_timeline_source_options_total_frames(options, 3);
  void *source = flight_create_timeline_source(options);
  flight_free_timeline_source_options(options);
  FlightNode *clip = flight_create_movie_clip();
  flight_set_movie_clip_source(clip, source);
  void *timeline = flight_get_movie_clip_timeline(clip);
  ok &= check(timeline != NULL, "setting a source gives the clip a timeline");

  struct script second = {0}, third = {0}, replacement = {0}, first = {0};
  void *frame1 = flight_create_timeline_frame_arg_from_frame(1);
  void *frame2 = flight_create_timeline_frame_arg_from_frame(2);
  void *frame3 = flight_create_timeline_frame_arg_from_frame(3);
  ok &= check(flight_create_frame_script(NULL, &second, on_release) == NULL && second.releases == 0,
              "a NULL script function creates nothing and releases nothing");
  attach(clip, NULL, frame2, &second);
  attach(clip, timeline, frame3, &third);
  ok &= check(second.releases == 0 && third.releases == 0,
              "dropping the caller's share keeps the attached script alive");
  void *read_back = flight_get_timeline_frame_script(timeline, frame2);
  ok &= check(read_back != NULL && flight_get_movie_clip_frame_script(clip, frame1) == NULL,
              "the frame's script reads back as a share, and an empty frame has none");
  flight_free_frame_script(read_back);
  ok &= check(second.releases == 0, "releasing a read-back share keeps the script attached");

  seek(clip, 2);
  ok &= check(second.calls == 1 && second.last_frame == 2 && third.calls == 0,
              "seeking runs only the script on that frame");
  ok &= check(second.clip_frame == 2, "the script receives the clip and may query it");
  seek(clip, 3);
  ok &= check(third.calls == 1 && third.last_frame == 3 && third.clip_frame == 3,
              "a script added through the timeline runs on its clip");

  attach(clip, NULL, frame2, &replacement);
  ok &= check(second.releases == 1 && replacement.releases == 0,
              "replacing a frame's script releases the prior context once");
  seek(clip, 2);
  ok &= check(second.calls == 1 && replacement.calls == 1, "the replacement runs instead");

  flight_remove_timeline_frame_script(timeline, frame3);
  ok &= check(third.releases == 1, "removing a script releases its context once");
  seek(clip, 3);
  ok &= check(third.calls == 1, "a removed script no longer runs");

  flight_clear_timeline_frame_scripts(timeline);
  ok &= check(replacement.releases == 1, "clearing releases every remaining context once");

  attach(clip, NULL, frame1, &first);
  // The timeline targets the clip that holds it; detaching it breaks the cycle so dropping the
  // last handle frees the timeline and the scripts it holds.
  ok &= check(flight_set_movie_clip_timeline(clip, NULL), "the clip detaches its timeline");
  ok &= check(first.releases == 0, "a script lives while its timeline does");
  flight_free_timeline_ref(timeline);
  ok &= check(first.releases == 1, "dropping the last timeline handle releases its scripts");
  ok &= check(second.releases == 1 && third.releases == 1 && replacement.releases == 1,
              "no context is released twice");

  flight_free_timeline_frame_arg(frame1);
  flight_free_timeline_frame_arg(frame2);
  flight_free_timeline_frame_arg(frame3);
  flight_free_node(clip);
  flight_free_timeline_source_ref(source);
  return ok;
}

static bool check_contact_validity(void) {
  bool ok = true;
  void *contact = flight_create_physics_2d_contact();
  ok &= check(flight_is_physics2d_contact_valid(contact), "a default contact is valid");
  flight_set_physics2_dcontact_normal_x(contact, NAN);
  ok &= check(!flight_is_physics2d_contact_valid(contact), "a NaN normal is invalid");
  flight_set_physics2_dcontact_normal_x(contact, 1.0);
  flight_set_physics2_dcontact_friction(contact, -1.0);
  ok &= check(!flight_is_physics2d_contact_valid(contact), "a negative friction is invalid");
  flight_set_physics2_dcontact_friction(contact, 0.5);
  ok &= check(flight_is_physics2d_contact_valid(contact), "restoring the fields makes it valid");
  flight_set_physics2_dcontact_point_count(contact, 1);
  ok &= check(!flight_is_physics2d_contact_valid(contact),
              "a point count past the stored points is invalid");
  flight_free_physics2_dcontact(contact);
  return ok;
}

int main(void) {
  bool ok = check_frame_scripts();
  ok &= check_contact_validity();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi frame scripts: ok\n");
  return 0;
}
