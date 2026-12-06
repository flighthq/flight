/* C builds structured diagnostic detail maps and transfers them into reports and MD5/3DS drop
 * tallies. Tally lists remain caller-owned, repeated categorical keys increment the first record,
 * and every accepted or refused call consumes a non-NULL detail map. LeakSanitizer catches lost
 * maps or lists. */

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

  void *md5_tallies = flight_vec_md5_drop_tally_entry_create();
  void *md5_detail = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_number(md5_detail, "joint", 4.0f), "fill an md5 detail");
  flight_tally_md5_drop(md5_tallies, 0, "md5.drop", "joint", md5_detail);
  void *md5_repeat = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_number(md5_repeat, "joint", 9.0f), "fill a repeated md5 detail");
  flight_tally_md5_drop(md5_tallies, 1, "md5.drop", "joint", md5_repeat);
  check(flight_vec_md5_drop_tally_entry_len(md5_tallies) == 1, "md5 keys aggregate");
  void *md5_entry = flight_vec_md5_drop_tally_entry_get(md5_tallies, 0);
  void *md5_value = flight_get_md5_drop_tally_entry_value(md5_entry);
  check(take_string_equals(flight_get_md5_drop_tally_entry_key(md5_entry), "md5.drop|joint"),
        "the md5 categorical key crosses");
  check(md5_value != NULL && flight_get_md5_drop_tally_count(md5_value) == 2,
        "the md5 tally counts repeated keys");
  check(take_string_equals(flight_get_md5_drop_tally_kind(md5_value), "md5.drop"),
        "the md5 kind crosses");
  check(flight_get_md5_drop_tally_severity(md5_value) == 0,
        "the md5 tally retains its first severity");

  void *three_ds_tallies = flight_vec_three_ds_drop_tally_entry_create();
  void *three_ds_detail = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_string(three_ds_detail, "chunk", "0x4000"), "fill a 3ds detail");
  flight_tally_three_ds_drop(three_ds_tallies, 1, "3ds.drop", "chunk", three_ds_detail);
  void *three_ds_repeat = flight_create_import_diagnostic_detail_map();
  check(flight_insert_import_diagnostic_detail_map_string(three_ds_repeat, "chunk", "0x4001"),
        "fill a repeated 3ds detail");
  flight_tally_three_ds_drop(three_ds_tallies, 0, "3ds.drop", "chunk", three_ds_repeat);
  check(flight_vec_three_ds_drop_tally_entry_len(three_ds_tallies) == 1, "3ds keys aggregate");
  void *three_ds_entry = flight_vec_three_ds_drop_tally_entry_get(three_ds_tallies, 0);
  void *three_ds_value = flight_get_three_ds_drop_tally_entry_value(three_ds_entry);
  check(take_string_equals(flight_get_three_ds_drop_tally_entry_key(three_ds_entry),
                           "3ds.drop|chunk"),
        "the 3ds categorical key crosses");
  check(three_ds_value != NULL && flight_get_three_ds_drop_tally_count(three_ds_value) == 2,
        "the 3ds tally counts repeated keys");
  check(take_string_equals(flight_get_three_ds_drop_tally_kind(three_ds_value), "3ds.drop"),
        "the 3ds kind crosses");
  check(flight_get_three_ds_drop_tally_severity(three_ds_value) == 1,
        "the 3ds tally retains its first severity");

  /* Required detail/text inputs and a wrong-family list are refused without mutating either tally.
   * Each non-NULL map is nevertheless transferred into the call and dropped on the refusal path. */
  flight_tally_md5_drop(md5_tallies, 0, "md5.drop", "joint", NULL);
  void *bad_kind = flight_create_import_diagnostic_detail_map();
  flight_tally_md5_drop(md5_tallies, 0, NULL, "joint", bad_kind);
  void *bad_discriminator = flight_create_import_diagnostic_detail_map();
  flight_tally_three_ds_drop(three_ds_tallies, 0, "3ds.drop", NULL, bad_discriminator);
  void *wrong_family = flight_create_import_diagnostic_detail_map();
  flight_tally_md5_drop(three_ds_tallies, 0, "md5.drop", "joint", wrong_family);
  check(flight_vec_md5_drop_tally_entry_len(md5_tallies) == 1 &&
            flight_vec_three_ds_drop_tally_entry_len(three_ds_tallies) == 1,
        "refused tallies leave both typed lists unchanged");

  /* With no collector, a valid call is the SDK's no-op but still takes and drops its detail map. */
  void *unrecorded = flight_create_import_diagnostic_detail_map();
  flight_tally_three_ds_drop(NULL, 0, "3ds.drop", "unrecorded", unrecorded);
  flight_vec_md5_drop_tally_entry_free(md5_tallies);
  flight_vec_three_ds_drop_tally_entry_free(three_ds_tallies);
  flight_vec_md5_drop_tally_entry_free(NULL);
  flight_vec_three_ds_drop_tally_entry_free(NULL);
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
