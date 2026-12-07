/* registerDragonBonesSectionHandler and registerDragonBonesTimelineHandler from C, with the SDK's
 * own typed readers and the actual DragonBones importer. One document is imported against a
 * registry that starts empty and gains one handler at a time:
 *
 *   no handlers                 the rig has no bones
 *   + "bones" section reader    the rig has the authored bones
 *   + "animations" reader       the "wave" animation imports with its authored length, but its bone
 *                               timeline is reported unregistered and its clip samples no channel
 *   + "bone" timeline reader    the timeline imports: the clip samples the authored rotate frames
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
    printf("flight-ffi dragon bones handlers: FAILED %s\n", what);
    failures += 1;
  }
}

static const char DRAGON_BONES[] =
    "{\"version\":\"5.5\",\"frameRate\":30,\"armature\":[{\"name\":\"rig\",\"frameRate\":30,"
    "\"bone\":[{\"name\":\"root\"},{\"name\":\"tip\",\"parent\":\"root\",\"transform\":{\"x\":5}}],"
    "\"slot\":[],\"animation\":[{\"name\":\"wave\",\"duration\":30,\"bone\":[{\"name\":\"tip\","
    "\"rotateFrame\":[{\"duration\":30,\"tweenEasing\":0,\"rotate\":0},"
    "{\"duration\":0,\"rotate\":90}]}]}]}]}";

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

static struct sampled sample(void *clip, double time) {
  double out[8] = {0};
  struct sampled sampled = {0, 0.0};
  flight_sample_animation_clip(out, 8, clip, time, visit, &sampled);
  return sampled;
}

static void *first_clip(void *imported) {
  void *animation = flight_get_skeleton2_dimport_animations_at(imported, 0);
  return flight_clone_skeleton2_dimport_animation_clip(animation);
}

int main(void) {
  void *registry = flight_create_dragon_bones_registry();
  void *diagnostics = flight_create_import_diagnostic_list();

  void *imported = flight_parse_dragon_bones_skeleton_with_registry(DRAGON_BONES, registry,
                                                                    diagnostics);
  check(imported != NULL && bone_index(imported, "root") == -1,
        "with no section handler the rig has no bones");
  flight_free_skeleton2_dimport(imported);

  FlightDragonBonesSectionHandler *bones = flight_get_dragon_bones_bones_section_reader();
  flight_register_dragon_bones_section_handler(registry, "bones", bones);
  flight_free_dragon_bones_section_handler(bones);
  imported = flight_parse_dragon_bones_skeleton_with_registry(DRAGON_BONES, registry, diagnostics);
  check(bone_index(imported, "root") == 0 && bone_index(imported, "tip") == 1,
        "the registered bones section reader imports the authored bones");
  check(flight_get_skeleton2_dimport_animations_len(imported) == 0,
        "no animations import without their section reader");
  flight_free_skeleton2_dimport(imported);

  FlightDragonBonesSectionHandler *animations = flight_get_dragon_bones_animations_section_reader();
  flight_register_dragon_bones_section_handler(registry, "animations", animations);
  flight_free_dragon_bones_section_handler(animations);
  flight_clear_import_diagnostic_list(diagnostics);
  imported = flight_parse_dragon_bones_skeleton_with_registry(DRAGON_BONES, registry, diagnostics);
  check(flight_get_skeleton2_dimport_animations_len(imported) == 1, "the wave animation imports");
  char *name = flight_get_skeleton2_dimport_animation_name(
      flight_get_skeleton2_dimport_animations_at(imported, 0));
  check(name != NULL && strcmp(name, "wave") == 0, "the animation keeps its name");
  flight_free_string(name);
  check(has_diagnostic(diagnostics, "dragonbones.bone-timeline-unregistered"),
        "an unregistered bone timeline is reported");
  void *empty = first_clip(imported);
  check(fabs(flight_get_animation_clip_duration(empty) - 1.0) < 1e-9,
        "the animation keeps its authored 30-frame length at 30 fps");
  check(sample(empty, 1.0).channels == 0, "without the timeline reader the clip has no channel");
  flight_free_animation_clip_ref(empty);
  flight_free_skeleton2_dimport(imported);

  FlightDragonBonesTimelineHandler *bone_timeline = flight_get_dragon_bones_bone_timeline_reader();
  flight_register_dragon_bones_timeline_handler(registry, "bone", bone_timeline);
  flight_free_dragon_bones_timeline_handler(bone_timeline);
  flight_clear_import_diagnostic_list(diagnostics);
  imported = flight_parse_dragon_bones_skeleton_with_registry(DRAGON_BONES, registry, diagnostics);
  check(!has_diagnostic(diagnostics, "dragonbones.bone-timeline-unregistered"),
        "a registered bone timeline is no longer reported");

  /* The clip copy outlives the import and samples the authored rotate frames. */
  void *clip = first_clip(imported);
  flight_free_skeleton2_dimport(imported);
  struct sampled at_end = sample(clip, 1.0);
  struct sampled midway = sample(clip, 0.5);
  check(at_end.channels >= 1 && fabs(at_end.first - 90.0) < 1e-9,
        "the clip reaches the last authored rotate frame");
  check(midway.channels >= 1 && fabs(midway.first - 45.0) < 1e-9,
        "the clip interpolates between the authored rotate frames");
  flight_free_animation_clip_ref(clip);

  flight_destroy_import_diagnostic_list(diagnostics);
  flight_free_dragon_bones_registry(registry);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi dragon bones handlers: ok\n");
  return 0;
}
