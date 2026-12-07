/* parseSpineColor, parseSpineDrawOrderTimeline and parseDragonBonesBoneTransform from C over their
 * one instantiation each, T = serde_json::Value, through the owned JSON carrier:
 *
 *   parseSpineColor            an 8-digit hex string of either case packs to RGBA; anything else,
 *                              a missing value included, reads as opaque white
 *   parseSpineDrawOrderTimeline frames against the setup slot names give one draw-position row per
 *                              key; a key naming an unknown slot is dropped and reported
 *   parseDragonBonesBoneTransform the modern rotate/skew form and the legacy skX/skY form map to
 *                              rotation and shear; missing fields take their defaults */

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
    printf("flight-ffi skeleton parser helpers: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(double actual, double expected) {
  return fabs(actual - expected) < 1e-9;
}

static uint32_t spine_color(const char *json) {
  void *value = flight_create_json_value(json);
  uint32_t color = flight_parse_spine_color(value);
  flight_free_json_value(value);
  return color;
}

static void spine_colors(void) {
  check(spine_color("\"ff8000c0\"") == 0xff8000c0u, "lowercase hex packs to RGBA");
  check(spine_color("\"00FF7F40\"") == 0x00ff7f40u, "uppercase hex packs to RGBA");
  check(spine_color("\"ff8000\"") == 0xffffffffu, "six digits read as opaque white");
  check(spine_color("\"zzzzzzzz\"") == 0xffffffffu, "non-hex digits read as opaque white");
  check(spine_color("123") == 0xffffffffu, "a non-string reads as opaque white");
  check(flight_parse_spine_color(NULL) == 0xffffffffu, "a missing color reads as opaque white");
}

static bool draw_order_is(void *timeline, const float *times, size_t keys, const float *rows) {
  float got_times[8] = {0};
  float got_rows[24] = {0};
  size_t times_len = 0;
  size_t rows_len = 0;
  return flight_get_skeleton2_ddraw_order_timeline_times(timeline, got_times, 8, &times_len) &&
         flight_get_skeleton2_ddraw_order_timeline_orderings(timeline, got_rows, 24, &rows_len) &&
         times_len == keys && rows_len == keys * 3 &&
         memcmp(got_times, times, keys * sizeof(float)) == 0 &&
         memcmp(got_rows, rows, keys * 3 * sizeof(float)) == 0;
}

static void spine_draw_order(void) {
  const char *const slots[] = {"a", "b", "c"};
  void *frames = flight_create_json_value(
      "[{\"time\":0},{\"time\":1,\"offsets\":[{\"slot\":\"a\",\"offset\":2}]},"
      "{\"time\":1.5,\"offsets\":[{\"slot\":\"ghost\",\"offset\":1}]},"
      "{\"time\":2,\"offsets\":[{\"slot\":\"c\",\"offset\":-2}]}]");
  void *diagnostics = flight_create_import_diagnostic_list();
  void *timeline = flight_parse_spine_draw_order_timeline(frames, slots, 3, diagnostics);
  const float times[] = {0.0f, 1.0f, 2.0f};
  const float rows[] = {0.0f, 1.0f, 2.0f, 2.0f, 0.0f, 1.0f, 1.0f, 2.0f, 0.0f};
  check(timeline != NULL && draw_order_is(timeline, times, 3, rows),
        "each resolved key gives the slots' draw positions");
  check(flight_get_import_diagnostic_list_length(diagnostics) == 1,
        "the unknown slot is reported once");
  char *kind = flight_get_import_diagnostic_list_kind(diagnostics, 0);
  check(kind != NULL && strcmp(kind, "spine.draworder-keyframe-unresolved") == 0,
        "the dropped key is reported as unresolved");
  flight_free_string(kind);
  check(flight_get_import_diagnostic_list_detail_length(diagnostics, 0) == 1 &&
            flight_get_import_diagnostic_list_detail_number(diagnostics, 0, 0) == 1.5f,
        "the report names the dropped key's time");
  flight_free_skeleton2_ddraw_order_timeline(timeline);
  flight_destroy_import_diagnostic_list(diagnostics);
  flight_free_json_value(frames);

  void *empty = flight_create_json_value("[]");
  check(flight_parse_spine_draw_order_timeline(empty, slots, 3, NULL) == NULL,
        "an empty timeline parses to nothing");
  check(flight_parse_spine_draw_order_timeline(NULL, slots, 3, NULL) == NULL,
        "a missing timeline parses to nothing");
  check(flight_parse_spine_draw_order_timeline(empty, NULL, 3, NULL) == NULL,
        "NULL slot names with a count are refused");
  flight_free_json_value(empty);
}

static bool transform_is(const char *json, double x, double y, double rotation, double shear_y,
                         double scale_x, double scale_y) {
  void *value = json == NULL ? NULL : flight_create_json_value(json);
  void *transform = flight_parse_dragon_bones_bone_transform(value);
  bool ok = transform != NULL && near(flight_get_dragon_bones_bone_transform_x(transform), x) &&
            near(flight_get_dragon_bones_bone_transform_y(transform), y) &&
            near(flight_get_dragon_bones_bone_transform_rotation(transform), rotation) &&
            near(flight_get_dragon_bones_bone_transform_shear_y(transform), shear_y) &&
            near(flight_get_dragon_bones_bone_transform_scale_x(transform), scale_x) &&
            near(flight_get_dragon_bones_bone_transform_scale_y(transform), scale_y);
  flight_free_dragon_bones_bone_transform(transform);
  flight_free_json_value(value);
  return ok;
}

static void dragon_bones_transforms(void) {
  check(transform_is("{\"x\":3,\"y\":4,\"rotate\":30,\"skew\":5,\"scX\":2,\"scY\":0.5}", 3.0, 4.0,
                     30.0, 5.0, 2.0, 0.5),
        "the modern form reads rotate and skew directly");
  check(transform_is("{\"x\":-1,\"skX\":50,\"skY\":20}", -1.0, 0.0, 20.0, 30.0, 1.0, 1.0),
        "the legacy form rotates by skY and shears by skX minus skY");
  check(transform_is("{}", 0.0, 0.0, 0.0, 0.0, 1.0, 1.0), "an empty transform takes the defaults");
  check(transform_is(NULL, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0), "a missing transform takes the defaults");
}

int main(void) {
  spine_colors();
  spine_draw_order();
  dragon_bones_transforms();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi skeleton parser helpers: ok\n");
  return 0;
}
