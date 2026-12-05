// A C caller reads Spine binary string references against a string table with an empty entry, and
// builds a value timeline whose curved segments become easings it samples, with the caller's
// diagnostics hearing about per-component curves that disagree.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "skeleton2d binary helpers: %s\n", message);
  }
  return condition;
}

static bool reads_string(void *reader, const char **strings, size_t count, const char *expected) {
  char *value = flight_read_spine_binary_string_reference(reader, strings, count);
  bool ok = expected == NULL ? value == NULL : value != NULL && strcmp(value, expected) == 0;
  flight_free_string(value);
  return ok;
}

static bool check_string_references(void) {
  bool ok = true;
  // Varint references are 1-based: 0 is no string, past the table is no string.
  uint8_t bytes[] = {1, 2, 3, 0};
  void *reader = flight_create_byte_reader(bytes, sizeof bytes, 0);
  const char *strings[] = {"root", NULL};
  ok &= check(reads_string(reader, strings, 2, "root"), "reference 1 reads the first string");
  ok &= check(reads_string(reader, strings, 2, NULL), "a NULL table entry reads as no string");
  ok &= check(reads_string(reader, strings, 2, NULL), "a reference past the table reads as no string");
  ok &= check(reads_string(reader, NULL, 0, NULL), "reference 0 reads as no string");
  flight_free_owned_byte_reader(reader);
  return ok;
}

static bool check_segment_easings(void) {
  bool ok = true;
  void *timeline = flight_create_spine_binary_value_timeline();
  double times[] = {0.0, 1.0, 2.0};
  double values[] = {0.0, 10.0, 10.0};
  double curve[] = {0.25, 0.0, 0.75, 10.0};
  flight_set_spine_binary_value_timeline_times(timeline, times, 3);
  flight_set_spine_binary_value_timeline_values(timeline, values, 3);
  ok &= check(flight_build_spine_binary_segment_easings(timeline, 1, NULL) == NULL,
              "a timeline without curves builds no easings");
  ok &= check(flight_push_spine_binary_value_timeline_curve(timeline, curve, 4) &&
                  flight_push_spine_binary_value_timeline_curve(timeline, NULL, 0) &&
                  !flight_push_spine_binary_value_timeline_curve(timeline, NULL, 4) &&
                  flight_get_spine_binary_value_timeline_curve_count(timeline) == 2,
              "a curved and a linear segment are pushed; NULL points with a length fail");

  void *easings = flight_build_spine_binary_segment_easings(timeline, 1, NULL);
  float early = -1.0f;
  float middle = -1.0f;
  float linear = -1.0f;
  ok &= check(easings != NULL && flight_build_spine_binary_segment_easings_result_len(easings) == 2,
              "each segment gets an easing slot");
  ok &= check(flight_sample_skeleton_2d_segment_easing(easings, 0, 0.25f, &early) &&
                  flight_sample_skeleton_2d_segment_easing(easings, 0, 0.5f, &middle) &&
                  early < 0.25f && middle > 0.49f && middle < 0.51f,
              "the curved segment eases in and out through its rebased control points");
  ok &= check(!flight_sample_skeleton_2d_segment_easing(easings, 1, 0.5f, &linear) &&
                  !flight_sample_skeleton_2d_segment_easing(easings, 2, 0.5f, &linear) &&
                  linear == -1.0f,
              "a linear or missing segment has no easing to sample");
  flight_build_spine_binary_segment_easings_result_free(easings);
  flight_free_spine_binary_value_timeline(timeline);

  // Two components whose curves rebase differently: the wider rise wins and the rest is reported.
  void *pair = flight_create_spine_binary_value_timeline();
  double pair_times[] = {0.0, 1.0};
  double pair_values[] = {0.0, 0.0, 10.0, 20.0};
  double pair_curve[] = {0.25, 0.0, 0.75, 10.0, 0.1, 0.0, 0.9, 20.0};
  flight_set_spine_binary_value_timeline_times(pair, pair_times, 2);
  flight_set_spine_binary_value_timeline_values(pair, pair_values, 4);
  flight_push_spine_binary_value_timeline_curve(pair, pair_curve, 8);
  void *diagnostics = flight_create_import_diagnostic_list();
  void *pair_easings = flight_build_spine_binary_segment_easings(pair, 2, diagnostics);
  char *origin = flight_get_import_diagnostic_list_origin(diagnostics, 0);
  ok &= check(pair_easings != NULL && flight_get_import_diagnostic_list_length(diagnostics) == 1 &&
                  origin != NULL && strcmp(origin, "buildSpineBinarySegmentEasings") == 0,
              "disagreeing component curves report into the caller's diagnostics");
  flight_free_string(origin);
  flight_build_spine_binary_segment_easings_result_free(pair_easings);
  flight_destroy_import_diagnostic_list(diagnostics);
  flight_free_spine_binary_value_timeline(pair);
  return ok;
}

int main(void) {
  bool ok = check_string_references();
  ok &= check_segment_easings();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi skeleton2d binary helpers: ok\n");
  return 0;
}
