/* The ordinal table from C, over its one C instantiation: OrdinalTable<serde_json::Value>. Each
 * vocabulary entry owns one dense slot; a lookup returns an owned copy of the stored JSON, and a
 * missing slot, an out-of-range ordinal or a NULL table returns NULL. This proves only the JSON
 * instantiation, not the generic table over every T. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi json ordinal table: FAILED %s\n", what);
    failures += 1;
  }
}

static bool owned_json_is(void *value, const char *expected) {
  char *text = value == NULL ? NULL : flight_get_json_value_text(value);
  bool ok = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  flight_free_json_value(value);
  return ok;
}

int main(void) {
  const char *vocabulary[] = {"circle", "rect", "path"};
  FlightJsonOrdinalTable *table = flight_create_json_ordinal_table(vocabulary, 3);
  check(table != NULL, "a table is created over a three-name vocabulary");
  for (size_t ordinal = 0; ordinal < 3; ordinal += 1) {
    check(flight_get_json_ordinal_table_entry(table, ordinal) == NULL, "every slot starts missing");
  }

  /* A stored value is copied in: the caller's value is freed at once and the slot still reads. */
  void *radius = flight_create_json_value("{\"radius\":2}");
  check(flight_set_json_ordinal_table_entry(table, 0, radius), "ordinal 0 stores a value");
  flight_free_json_value(radius);
  void *json_null = flight_create_json_value("null");
  check(flight_set_json_ordinal_table_entry(table, 2, json_null), "ordinal 2 stores JSON null");

  void *first = flight_get_json_ordinal_table_entry(table, 0);
  void *second = flight_get_json_ordinal_table_entry(table, 0);
  check(first != NULL && second != NULL && first != second, "each lookup returns its own copy");
  check(owned_json_is(first, "{\"radius\":2}"), "ordinal 0 reads back its value");
  check(owned_json_is(second, "{\"radius\":2}"), "a second copy reads the same value");
  check(flight_get_json_ordinal_table_entry(table, 1) == NULL, "an unset ordinal is missing");
  check(owned_json_is(flight_get_json_ordinal_table_entry(table, 2), "null"),
        "a stored JSON null is an owned value, not a missing slot");

  /* Ordinals past the vocabulary are missing for reads and refused for writes. */
  check(flight_get_json_ordinal_table_entry(table, 3) == NULL, "the ordinal past the end is missing");
  check(flight_get_json_ordinal_table_entry(table, SIZE_MAX) == NULL, "SIZE_MAX is missing");
  check(!flight_set_json_ordinal_table_entry(table, 3, json_null), "a write past the end is refused");

  /* A NULL value clears a slot back to missing. */
  check(flight_set_json_ordinal_table_entry(table, 0, NULL), "a NULL value clears ordinal 0");
  check(flight_get_json_ordinal_table_entry(table, 0) == NULL, "a cleared ordinal is missing");

  check(flight_get_json_ordinal_table_entry(NULL, 0) == NULL, "a NULL table reads missing");
  check(!flight_set_json_ordinal_table_entry(NULL, 0, json_null), "a NULL table refuses a write");
  flight_free_json_value(json_null);
  flight_free_json_ordinal_table(table);
  flight_free_json_ordinal_table(NULL);

  /* An empty vocabulary has no slots; malformed vocabularies are refused. */
  FlightJsonOrdinalTable *empty = flight_create_json_ordinal_table(NULL, 0);
  check(empty != NULL, "an empty vocabulary makes a table");
  check(flight_get_json_ordinal_table_entry(empty, 0) == NULL, "an empty table has no ordinal 0");
  flight_free_json_ordinal_table(empty);
  check(flight_create_json_ordinal_table(NULL, 1) == NULL, "a NULL vocabulary with a count is refused");
  const char *holed[] = {"circle", NULL};
  check(flight_create_json_ordinal_table(holed, 2) == NULL, "a NULL vocabulary name is refused");
  const char *invalid[] = {"\xff"};
  check(flight_create_json_ordinal_table(invalid, 1) == NULL, "an invalid UTF-8 name is refused");

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi json ordinal table: ok\n");
  return 0;
}
