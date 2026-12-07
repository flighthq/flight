/* registerSpineJsonSectionHandler and registerSpineJsonTimelineHandler from C, with the SDK's own
 * typed readers and the actual Spine JSON importer. One document is imported against a registry
 * that starts empty and gains one handler at a time:
 *
 *   no handlers                 the rig has no bones
 *   + "bones" section reader    the rig has the authored bones
 *   + "animations" reader       the "wave" animation imports, but its bone timeline is reported
 *                               unregistered and its clip has no keyframes (duration 0)
 *   + "bone" timeline reader    the timeline imports: the clip lasts 1 second and samples the
 *                               authored rotation keys
 *
 * Only the bones and animations section readers and the bone timeline reader are exercised. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spine json handlers: FAILED %s\n", what);
    failures += 1;
  }
}

static const char SPINE[] =
    "{\"skeleton\":{},\"bones\":[{\"name\":\"root\"},"
    "{\"name\":\"tip\",\"parent\":\"root\",\"x\":5}],"
    "\"animations\":{\"wave\":{\"bones\":{\"tip\":{\"rotate\":["
    "{\"time\":0,\"value\":0},{\"time\":1,\"value\":90}]}}}}}";

static bool has_diagnostic(void *diagnostics, const char *kind) {
  for (size_t i = 0; i < flight_get_import_diagnostic_list_length(diagnostics); i += 1) {
    char *found = flight_get_import_diagnostic_list_kind(diagnostics, i);
    bool match = found != NULL && strcmp(found, kind) == 0;
    flight_free_string(found);
    if (match) {
      return true;
    }
  }
  return false;
}

static int32_t bone_index(void *imported, const char *name) {
  return flight_get_skeleton_2d_bone_index_by_name(
      (void *)flight_get_skeleton2_dimport_skeleton(imported), name);
}

/* The duration of the first imported animation's clip, or -1 when there is none. */
static double first_clip_duration(void *imported) {
  if (flight_get_skeleton2_dimport_animations_len(imported) == 0) {
    return -1.0;
  }
  void *animation = flight_get_skeleton2_dimport_animations_at(imported, 0);
  void *clip = flight_clone_skeleton2_dimport_animation_clip(animation);
  double duration = flight_get_animation_clip_duration(clip);
  flight_free_animation_clip_ref(clip);
  return duration;
}

struct sampled {
  int channels;
  double first;
};

static void visit(void *context, void *values, size_t length, void *channel, size_t index) {
  struct sampled *sampled = context;
  const double *samples = values;
  (void)channel;
  (void)index;
  if (length > 0 && sampled->channels == 0) {
    sampled->first = samples[0];
  }
  sampled->channels += 1;
}

int main(void) {
  void *registry = flight_create_spine_json_registry();
  void *diagnostics = flight_create_import_diagnostic_list();

  void *imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  check(imported != NULL && bone_index(imported, "root") == -1,
        "with no section handler the rig has no bones");
  flight_free_skeleton2_dimport(imported);

  FlightSpineJsonSectionHandler *bones = flight_get_spine_json_bones_section_reader();
  flight_register_spine_json_section_handler(registry, "bones", bones);
  flight_free_spine_json_section_handler(bones);
  imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  check(bone_index(imported, "root") == 0 && bone_index(imported, "tip") == 1,
        "the registered bones section reader imports the authored bones");
  check(flight_get_skeleton2_dimport_animations_len(imported) == 0,
        "no animations import without their section reader");
  flight_free_skeleton2_dimport(imported);

  FlightSpineJsonSectionHandler *animations = flight_get_spine_json_animations_section_reader();
  flight_register_spine_json_section_handler(registry, "animations", animations);
  flight_free_spine_json_section_handler(animations);
  flight_clear_import_diagnostic_list(diagnostics);
  imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  check(flight_get_skeleton2_dimport_animations_len(imported) == 1, "the wave animation imports");
  char *name = flight_get_skeleton2_dimport_animation_name(
      flight_get_skeleton2_dimport_animations_at(imported, 0));
  check(name != NULL && strcmp(name, "wave") == 0, "the animation keeps its name");
  flight_free_string(name);
  check(has_diagnostic(diagnostics, "spine.bone-timeline-unregistered"),
        "an unregistered bone timeline is reported");
  check(first_clip_duration(imported) == 0.0, "without the timeline reader the clip is empty");
  flight_free_skeleton2_dimport(imported);

  FlightSpineJsonTimelineHandler *bone_timeline = flight_get_spine_json_bone_timeline_reader();
  flight_register_spine_json_timeline_handler(registry, "bone", bone_timeline);
  flight_free_spine_json_timeline_handler(bone_timeline);
  flight_clear_import_diagnostic_list(diagnostics);
  imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  check(!has_diagnostic(diagnostics, "spine.bone-timeline-unregistered"),
        "a registered bone timeline is no longer reported");
  check(first_clip_duration(imported) == 1.0, "the bone timeline's keys give the clip its length");

  /* The clip copy outlives the import and samples the authored rotation keys. */
  void *clip = flight_clone_skeleton2_dimport_animation_clip(
      flight_get_skeleton2_dimport_animations_at(imported, 0));
  flight_free_skeleton2_dimport(imported);
  double out[8] = {0};
  struct sampled at_end = {0, 0.0};
  flight_sample_animation_clip(out, 8, clip, 1.0, visit, &at_end);
  struct sampled midway = {0, 0.0};
  flight_sample_animation_clip(out, 8, clip, 0.5, visit, &midway);
  check(at_end.channels >= 1 && fabs(at_end.first - 90.0) < 1e-9,
        "the clip reaches the last authored rotation key");
  check(midway.channels >= 1 && fabs(midway.first - 45.0) < 1e-9,
        "the clip interpolates between the authored keys");
  flight_free_animation_clip_ref(clip);
  check(flight_clone_skeleton2_dimport_animation_clip(NULL) == NULL,
        "a NULL animation has no clip");

  flight_destroy_import_diagnostic_list(diagnostics);
  flight_free_spine_json_registry(registry);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi spine json handlers: ok\n");
  return 0;
}
