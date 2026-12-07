/* The Spine JSON deform, event, ik, path and transform timeline readers from C. Each is a stub that
 * skips its timeline group with a "spine.<kind>-timeline-unsupported" diagnostic counting the
 * group's entries; that diagnostic is the reader's only importer output. One animation carries all
 * five groups, each with a different number of entries. Registering a single reader turns its kind
 * from reported-unregistered into reported-unsupported with its own count, while the other kinds
 * stay unregistered. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spine json stub timeline readers: FAILED %s\n", what);
    failures += 1;
  }
}

static const char SPINE[] =
    "{\"skeleton\":{},\"bones\":[{\"name\":\"root\"}],\"animations\":{\"all\":{"
    "\"deform\":{\"default\":{}},"
    "\"events\":[{\"time\":0},{\"time\":1}],"
    "\"ik\":{\"a\":[],\"b\":[],\"c\":[]},"
    "\"path\":{\"p\":{},\"q\":{},\"r\":{},\"s\":{}},"
    "\"transform\":{\"t1\":[],\"t2\":[],\"t3\":[],\"t4\":[],\"t5\":[]}}}}";

typedef FlightSpineJsonTimelineHandler *(*reader_fn)(void);

struct stub {
  const char *kind;
  reader_fn reader;
  double entries;
};

/* The index of the diagnostic of this kind, or -1. */
static long find(void *diagnostics, const char *kind) {
  for (size_t i = 0; i < flight_get_import_diagnostic_list_length(diagnostics); i += 1) {
    char *found = flight_get_import_diagnostic_list_kind(diagnostics, i);
    bool match = found != NULL && strcmp(found, kind) == 0;
    flight_free_string(found);
    if (match) {
      return (long)i;
    }
  }
  return -1;
}

static double count_of(void *diagnostics, long index) {
  size_t details = flight_get_import_diagnostic_list_detail_length(diagnostics, (size_t)index);
  for (size_t j = 0; j < details; j += 1) {
    char *key = flight_get_import_diagnostic_list_detail_key(diagnostics, (size_t)index, j);
    bool is_count = key != NULL && strcmp(key, "count") == 0;
    flight_free_string(key);
    if (is_count) {
      return flight_get_import_diagnostic_list_detail_number(diagnostics, (size_t)index, j);
    }
  }
  return -1.0;
}

static void *import_with(reader_fn reader, const char *kind, void *diagnostics) {
  void *registry = flight_create_spine_json_registry();
  FlightSpineJsonSectionHandler *bones = flight_get_spine_json_bones_section_reader();
  FlightSpineJsonSectionHandler *animations = flight_get_spine_json_animations_section_reader();
  flight_register_spine_json_section_handler(registry, "bones", bones);
  flight_register_spine_json_section_handler(registry, "animations", animations);
  flight_free_spine_json_section_handler(animations);
  flight_free_spine_json_section_handler(bones);
  if (reader != NULL) {
    FlightSpineJsonTimelineHandler *handler = reader();
    flight_register_spine_json_timeline_handler(registry, kind, handler);
    flight_free_spine_json_timeline_handler(handler);
  }
  flight_clear_import_diagnostic_list(diagnostics);
  void *imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, diagnostics);
  flight_free_spine_json_registry(registry);
  return imported;
}

static bool reported(void *diagnostics, const char *kind, const char *outcome) {
  char name[64];
  snprintf(name, sizeof name, "spine.%s-timeline-%s", kind, outcome);
  return find(diagnostics, name) >= 0;
}

int main(void) {
  const struct stub stubs[] = {
      {"deform", flight_get_spine_json_deform_timeline_reader, 1.0},
      {"event", flight_get_spine_json_event_timeline_reader, 2.0},
      {"ik", flight_get_spine_json_ik_timeline_reader, 3.0},
      {"path", flight_get_spine_json_path_timeline_reader, 4.0},
      {"transform", flight_get_spine_json_transform_timeline_reader, 5.0},
  };
  const size_t count = sizeof stubs / sizeof stubs[0];
  void *diagnostics = flight_create_import_diagnostic_list();

  void *imported = import_with(NULL, NULL, diagnostics);
  check(imported != NULL, "the document imports without the stub readers");
  for (size_t i = 0; i < count; i += 1) {
    check(reported(diagnostics, stubs[i].kind, "unregistered") &&
              !reported(diagnostics, stubs[i].kind, "unsupported"),
          "every timeline kind starts unregistered");
  }
  flight_free_skeleton2_dimport(imported);

  for (size_t i = 0; i < count; i += 1) {
    imported = import_with(stubs[i].reader, stubs[i].kind, diagnostics);
    check(!reported(diagnostics, stubs[i].kind, "unregistered"),
          "a registered reader's kind is no longer unregistered");
    char name[64];
    snprintf(name, sizeof name, "spine.%s-timeline-unsupported", stubs[i].kind);
    long index = find(diagnostics, name);
    check(index >= 0 && count_of(diagnostics, index) == stubs[i].entries,
          "the registered reader skips its own group and counts its entries");
    for (size_t j = 0; j < count; j += 1) {
      if (j != i) {
        check(reported(diagnostics, stubs[j].kind, "unregistered") &&
                  !reported(diagnostics, stubs[j].kind, "unsupported"),
              "the other kinds stay unregistered");
      }
    }
    flight_free_skeleton2_dimport(imported);
  }

  flight_destroy_import_diagnostic_list(diagnostics);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi spine json stub timeline readers: ok\n");
  return 0;
}
