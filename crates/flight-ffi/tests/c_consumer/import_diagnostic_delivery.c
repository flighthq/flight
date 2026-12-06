/* Diagnostics reported from C reach the list a caller collects into, in report order, and read
 * back through the SDK's own formatter. The detail map is taken by every report, including one
 * dropped by a NULL sink and one refused for a missing kind or origin, so the caller never frees a
 * reported map (LeakSanitizer would report any map left behind). */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi import diagnostic delivery: FAILED %s\n", what);
    failures += 1;
  }
}

static bool take_equal(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  if (!equal && text != NULL) {
    printf("got: %s\n", text);
  }
  flight_free_string(text);
  return equal;
}

static void *detail_with_count(float count) {
  void *detail = flight_create_import_diagnostic_detail_map();
  flight_insert_import_diagnostic_detail_map_number(detail, "count", count);
  return detail;
}

int main(void) {
  uint32_t reject = flight_get_import_diagnostic_severity_reject();
  uint32_t skip = flight_get_import_diagnostic_severity_skip();
  void *list = flight_create_import_diagnostic_list();
  check(flight_get_import_diagnostic_list_length(list) == 0, "a new list is empty");

  flight_report_import_diagnostic(list, reject, "font.woff.table", "readWoffFont",
                                  detail_with_count(3.0f));
  flight_report_import_diagnostic(list, skip, "font.woff.empty", "readWoffFont", NULL);
  check(flight_get_import_diagnostic_list_length(list) == 2, "each report is delivered once");
  check((uint32_t)flight_get_import_diagnostic_list_severity(list, 0) == reject &&
            (uint32_t)flight_get_import_diagnostic_list_severity(list, 1) == skip,
        "reports keep their order and severity");
  check(take_equal(flight_get_import_diagnostic_list_origin(list, 1), "readWoffFont"),
        "the origin is delivered");
  check(take_equal(flight_format_import_diagnostic(list, 0),
                   "Reject readWoffFont: font.woff.table count=3"),
        "the SDK formats the delivered diagnostic with its detail");
  check(take_equal(flight_format_import_diagnostic(list, 1), "Skip readWoffFont: font.woff.empty"),
        "a diagnostic without detail formats without it");
  check(flight_format_import_diagnostic(list, 2) == NULL, "no diagnostic past the end");

  /* Every remaining report takes its detail map without appending to the list. */
  flight_report_import_diagnostic(NULL, reject, "font.woff.table", "readWoffFont",
                                  detail_with_count(1.0f));
  flight_report_import_diagnostic(list, reject, NULL, "readWoffFont", detail_with_count(1.0f));
  flight_report_import_diagnostic(list, reject, "font.woff.table", NULL, detail_with_count(1.0f));
  check(flight_get_import_diagnostic_list_length(list) == 2,
        "dropped and refused reports deliver nothing");

  flight_destroy_import_diagnostic_list(list);
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi import diagnostic delivery: ok");
  return 0;
}
