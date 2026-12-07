/* The Spine JSON slots and skins section readers and the slot timeline reader from C, verified
 * through the actual importer. Each stage imports against a registry in the Spine section order
 * (sections run in registration order) holding the bones and animations readers plus:
 *
 *   nothing more              the "pulse" slot timeline is reported unregistered
 *   the "slot" timeline reader  it is no longer reported, but without slots its slot name
 *                              resolves to nothing, so no channel
 *   and the "slots" reader     the slot resolves: the clip gains a color channel whose red
 *                              component runs from the authored 1 to 0
 *   and the "skins" reader     the "default" and "alt" skins import and are found by name
 *
 * C has no view of a skeleton's slots or a skin's attachments, so slots are verified through the
 * slot timeline they resolve and skins through their names. */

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
    printf("flight-ffi spine json slot skin readers: FAILED %s\n", what);
    failures += 1;
  }
}

static const char SPINE[] =
    "{\"skeleton\":{},\"bones\":[{\"name\":\"root\"}],"
    "\"slots\":[{\"name\":\"body\",\"bone\":\"root\",\"color\":\"ff0000ff\"}],"
    "\"skins\":[{\"name\":\"default\",\"attachments\":{\"body\":{\"box\":"
    "{\"width\":10,\"height\":10}}}},{\"name\":\"alt\",\"attachments\":{}}],"
    "\"animations\":{\"pulse\":{\"slots\":{\"body\":{\"rgba\":["
    "{\"time\":0,\"color\":\"ff0000ff\"},{\"time\":1,\"color\":\"0000ffff\"}]}}}}}";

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

static struct sampled sample(void *imported, double time) {
  void *clip = flight_clone_skeleton2_dimport_animation_clip(
      flight_get_skeleton2_dimport_animations_at(imported, 0));
  double out[8] = {0};
  struct sampled sampled = {0, 0.0};
  flight_sample_animation_clip(out, 8, clip, time, visit, &sampled);
  flight_free_animation_clip_ref(clip);
  return sampled;
}

static void register_section(void *registry, const char *kind, FlightSpineJsonSectionHandler *h) {
  flight_register_spine_json_section_handler(registry, kind, h);
  flight_free_spine_json_section_handler(h);
}

static bool has_skin(void *imported, const char *name) {
  return flight_get_skeleton_2d_skin((void *)flight_get_skeleton2_dimport_skeleton(imported),
                                     name) != NULL;
}

/* A registry in the Spine section order (bones, slots, skins, animations), since sections run in
 * registration order and the animations reader resolves timelines against the slots read before. */
static void *create_registry(bool slots, bool skins, bool slot_timeline) {
  void *registry = flight_create_spine_json_registry();
  register_section(registry, "bones", flight_get_spine_json_bones_section_reader());
  if (slots) {
    register_section(registry, "slots", flight_get_spine_json_slots_section_reader());
  }
  if (skins) {
    register_section(registry, "skins", flight_get_spine_json_skins_section_reader());
  }
  register_section(registry, "animations", flight_get_spine_json_animations_section_reader());
  if (slot_timeline) {
    FlightSpineJsonTimelineHandler *reader = flight_get_spine_json_slot_timeline_reader();
    flight_register_spine_json_timeline_handler(registry, "slot", reader);
    flight_free_spine_json_timeline_handler(reader);
  }
  return registry;
}

static void *import(bool slots, bool skins, bool slot_timeline, void *diagnostics) {
  void *registry = create_registry(slots, skins, slot_timeline);
  flight_clear_import_diagnostic_list(diagnostics);
  void *imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  flight_free_spine_json_registry(registry);
  return imported;
}

int main(void) {
  void *diagnostics = flight_create_import_diagnostic_list();

  void *imported = import(false, false, false, diagnostics);
  check(has_diagnostic(diagnostics, "spine.slot-timeline-unregistered"),
        "an unregistered slot timeline is reported");
  check(sample(imported, 0.0).channels == 0,
        "without the slot timeline reader there is no channel");
  check(!has_skin(imported, "default"), "without the skins reader there is no skin");
  flight_free_skeleton2_dimport(imported);

  imported = import(false, false, true, diagnostics);
  check(!has_diagnostic(diagnostics, "spine.slot-timeline-unregistered"),
        "a registered slot timeline is no longer reported");
  check(sample(imported, 0.0).channels == 0,
        "without the slots reader the timeline's slot resolves to nothing");
  flight_free_skeleton2_dimport(imported);

  imported = import(true, false, true, diagnostics);
  struct sampled start = sample(imported, 0.0);
  struct sampled midway = sample(imported, 0.5);
  struct sampled end = sample(imported, 1.0);
  check(start.channels == 1 && fabs(start.first - 1.0) < 1e-9,
        "the resolved slot's color channel starts at the authored red");
  check(fabs(midway.first - 0.5) < 1e-9 && fabs(end.first) < 1e-9,
        "the color channel runs to the authored blue");
  check(!has_skin(imported, "default"), "slots alone bring in no skin");
  flight_free_skeleton2_dimport(imported);

  imported = import(true, true, true, diagnostics);
  check(has_skin(imported, "default") && has_skin(imported, "alt") &&
            !has_skin(imported, "missing"),
        "the skins reader imports the authored skins by name");
  flight_free_skeleton2_dimport(imported);

  flight_destroy_import_diagnostic_list(diagnostics);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi spine json slot skin readers: ok\n");
  return 0;
}
