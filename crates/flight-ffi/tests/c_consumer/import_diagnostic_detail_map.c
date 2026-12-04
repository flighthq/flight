/* C builds a structured import diagnostic detail map one typed field at a time and reports it into a
 * caller-owned diagnostic list; the report consumes the map, and NULL reports a detail-free
 * diagnostic. A tally takes its detail as required: NULL is refused, never aborting. Inserts refuse a NULL map, a NULL key and NULL text, and a repeated key replaces its
 * value. An unconsumed map is released by its free; LeakSanitizer fails the run if one is kept. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi import diagnostic detail map: FAILED %s\n", what);
    failures += 1;
  }
}

static bool take_string_equals(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return equal;
}

int main(void) {
  void *list = flight_create_import_diagnostic_list();
  void *detail = flight_create_import_diagnostic_detail_map();
  check(detail != NULL, "create an empty detail map");
  check(flight_insert_import_diagnostic_detail_map_number(detail, "count", 2.0f), "insert a number");
  check(flight_insert_import_diagnostic_detail_map_number(detail, "count", 3.0f), "replace a number");
  check(flight_insert_import_diagnostic_detail_map_bool(detail, "fatal", true), "insert a bool");
  check(flight_insert_import_diagnostic_detail_map_string(detail, "tag", "glyf"), "insert text");
  check(!flight_insert_import_diagnostic_detail_map_string(detail, "tag", NULL), "NULL text is refused");
  check(!flight_insert_import_diagnostic_detail_map_bool(detail, NULL, true), "a NULL key is refused");
  check(!flight_insert_import_diagnostic_detail_map_bool(NULL, "fatal", true), "a NULL map is refused");
  check(!flight_insert_import_diagnostic_detail_map_string(detail, "\xff", "x"), "a non-UTF-8 key is refused");

  flight_report_import_diagnostic(list, 1, "font.woff.table", "readWoffFont", detail);
  flight_report_import_diagnostic(list, 3, "font.woff.empty", "readWoffFont", NULL);
  check(flight_get_import_diagnostic_list_length(list) == 2, "each report appends one diagnostic");
  check(flight_get_import_diagnostic_list_severity(list, 0) == 1, "the first report is Recover");
  check(take_string_equals(flight_get_import_diagnostic_list_kind(list, 0), "font.woff.table"), "the kind crosses");
  check(flight_get_import_diagnostic_list_detail_length(list, 0) == 3, "a replaced key keeps one entry");
  /* Detail entries read back in sorted key order: count, fatal, tag. */
  check(take_string_equals(flight_get_import_diagnostic_list_detail_key(list, 0, 0), "count"), "first key");
  check(flight_get_import_diagnostic_list_detail_number(list, 0, 0) == 3.0f, "the replacement number wins");
  check(flight_get_import_diagnostic_list_detail_bool(list, 0, 1), "the bool crosses");
  check(take_string_equals(flight_get_import_diagnostic_list_detail_string(list, 0, 2), "glyf"), "the text crosses");
  check(flight_get_import_diagnostic_list_detail_length(list, 1) == 0, "a NULL map reports no detail");

  /* A report with no collector still consumes its map. */
  void *dropped = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_bool(dropped, "unused", false), "fill a dropped map");
  flight_report_import_diagnostic(NULL, 0, "font.woff.unused", "readWoffFont", dropped);

  /* The tallies take their first detail by value: NULL is refused without aborting, and a map is
   * consumed even when there is no tally list to record into. */
  flight_tally_md5_drop(NULL, 0, "md5.drop", "joint", NULL);
  flight_tally_three_ds_drop(NULL, 0, "3ds.drop", "chunk", NULL);
  void *md5_detail = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_number(md5_detail, "joint", 4.0f), "fill an md5 detail");
  flight_tally_md5_drop(NULL, 0, "md5.drop", "joint", md5_detail);
  void *three_ds_detail = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_string(three_ds_detail, "chunk", "0x4000"), "fill a 3ds detail");
  flight_tally_three_ds_drop(NULL, 0, "3ds.drop", "chunk", three_ds_detail);
  /* A refused report (NULL kind) still consumes the map it was given. */
  void *refused = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_bool(refused, "refused", true), "fill a refused map");
  flight_report_import_diagnostic(list, 0, NULL, "readWoffFont", refused);
  check(flight_get_import_diagnostic_list_length(list) == 2, "a refused report appends nothing");

  void *unconsumed = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_string(unconsumed, "kept", "freed"), "fill an unconsumed map");
  flight_free_import_diagnostic_detail_map(unconsumed);
  flight_free_import_diagnostic_detail_map(NULL);

  flight_destroy_import_diagnostic_list(list);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi import diagnostic detail map: ok\n");
  return 0;
}
