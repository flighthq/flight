/* Spatial indexing notices from C: the SDK formats each notice kind into its caller-facing
 * sentence, and a guard built from a C callback receives notices both when C reports one and when a
 * spatial index reports one during a real operation, here removing an id that was never indexed.
 * The installed guard keeps its context after the caller frees its handle and releases it exactly
 * once when cleared; a cleared guard receives nothing. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spatial indexing notices: FAILED %s\n", what);
    failures += 1;
  }
}

static bool take_equal(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  if (!equal) {
    printf("got: %s\nexpected: %s\n", text == NULL ? "(null)" : text, expected);
  }
  flight_free_string(text);
  return equal;
}

struct Delivered {
  int calls;
  int releases;
  double cell_size;
  uint32_t operation;
  uint32_t reason;
  char text[512];
};

static void deliver(void *ctx, void *notice) {
  struct Delivered *delivered = ctx;
  delivered->calls += 1;
  delivered->cell_size = flight_get_spatial_indexing_notice_cell_size(notice);
  delivered->operation = flight_get_spatial_indexing_notice_operation(notice);
  delivered->reason = UINT32_MAX;
  flight_get_spatial_indexing_notice_reason(notice, &delivered->reason);
  char *text = flight_format_spatial_indexing_notice(notice);
  snprintf(delivered->text, sizeof delivered->text, "%s", text == NULL ? "" : text);
  flight_free_string(text);
}

static void release_delivered(void *ctx) {
  struct Delivered *delivered = ctx;
  delivered->releases += 1;
}

/* Operation and reason discriminants in declaration order. */
enum { INSERT = 0, UPDATE = 1, REMOVE = 2 };
enum { INVALID_CELL_SIZE = 0, INVERTED_BOUNDS = 1, MISSING_ID = 2 };
enum { OVERFLOW_MODE = 3 };

static const char INVALID_CELL_SIZE_TEXT[] =
    "the uniform grid's cellSize (0) must be a positive finite number. insertSpatialObject(7) used "
    "the bounded overflow path instead, so results remain correct but queries scan this object.";

static void check_formatting(void) {
  void *notice = flight_create_invalid_cell_size_spatial_indexing_notice();
  check(take_equal(flight_format_spatial_indexing_notice(notice), INVALID_CELL_SIZE_TEXT),
        "an invalid cell size notice names the cell size and the overflow fallback");

  flight_set_spatial_indexing_notice_reason(notice, INVERTED_BOUNDS);
  check(take_equal(flight_format_spatial_indexing_notice(notice),
                   "insertSpatialObject(7): no minimum may exceed its matching maximum, so the "
                   "object was not indexed and no query will return it. The operation returns false "
                   "for this \xe2\x80\x94 normalize or correct the bounds upstream."),
        "an inverted bounds notice explains the declined insert");

  flight_set_spatial_indexing_notice_reason(notice, MISSING_ID);
  flight_set_spatial_indexing_notice_operation(notice, REMOVE);
  check(take_equal(flight_format_spatial_indexing_notice(notice),
                   "removeSpatialObject(7): the id was not indexed, so removal was a no-op. Check "
                   "the object's indexing lifecycle if this was unexpected."),
        "a missing id on remove is a no-op notice");

  flight_clear_spatial_indexing_notice_reason(notice);
  flight_set_spatial_indexing_notice_operation(notice, UPDATE);
  flight_set_spatial_indexing_notice_mode(notice, OVERFLOW_MODE);
  flight_set_spatial_indexing_notice_would_occupy_bucket_count(notice, 2048.0);
  char expected[512];
  snprintf(expected, sizeof expected,
           "updateSpatialObject(7): the bounds span 2048 cells, over the %u per-object budget, so "
           "the object is held in the flat overflow list instead of the grid. Results are "
           "unaffected. If this is not a one-off outlier, the grid's cellSize is too small for the "
           "objects being indexed \xe2\x80\x94 size it to a typical object.",
           flight_max_indexed_cells_per_object());
  check(take_equal(flight_format_spatial_indexing_notice(notice), expected),
        "an overflow notice names the span and the per-object budget");
  check(flight_format_spatial_indexing_notice(NULL) == NULL, "a NULL notice formats to NULL");
  flight_free_spatial_indexing_notice(notice);
}

static void check_delivery(void) {
  struct Delivered delivered = {0};
  check(flight_create_spatial_indexing_guard(NULL, &delivered, release_delivered) == NULL &&
            delivered.releases == 0,
        "a NULL callback builds no guard and retains nothing");
  void *guard = flight_create_spatial_indexing_guard(deliver, &delivered, release_delivered);
  check(guard != NULL, "a guard is built from a C callback");
  flight_set_spatial_indexing_guard(guard);
  flight_free_spatial_indexing_guard(guard);
  check(delivered.releases == 0, "the installed guard keeps its context");

  void *notice = flight_create_invalid_cell_size_spatial_indexing_notice();
  flight_report_spatial_indexing(notice);
  check(delivered.calls == 1 && strcmp(delivered.text, INVALID_CELL_SIZE_TEXT) == 0 &&
            delivered.operation == INSERT && delivered.reason == INVALID_CELL_SIZE,
        "a notice reported from C reaches the guard and formats inside it");
  flight_report_spatial_indexing(NULL);
  check(delivered.calls == 1, "a NULL notice is not delivered");

  /* A real index operation reports through the same guard. */
  void *index = flight_create_spatial_index_2d(flight_create_uniform_grid_spatial_backend_2d(10.0));
  flight_remove_spatial_object_2d(index, 42);
  check(delivered.calls == 2 && delivered.cell_size == 10.0 && delivered.operation == REMOVE &&
            delivered.reason == MISSING_ID,
        "removing an unindexed id delivers the grid's missing-id notice");
  check(strcmp(delivered.text,
               "removeSpatialObject(42): the id was not indexed, so removal was a no-op. Check the "
               "object's indexing lifecycle if this was unexpected.") == 0,
        "the delivered notice names the removed id");

  flight_set_spatial_indexing_guard(NULL);
  check(delivered.releases == 1, "clearing the guard releases its context once");
  flight_remove_spatial_object_2d(index, 43);
  flight_report_spatial_indexing(notice);
  check(delivered.calls == 2, "a cleared guard receives nothing");

  flight_free_spatial_index2_d(index);
  flight_free_spatial_indexing_notice(notice);
  flight_free_spatial_indexing_guard(NULL);
  check(delivered.releases == 1, "the context is released exactly once");
}

int main(void) {
  check_formatting();
  check_delivery();
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi spatial indexing notices: ok");
  return 0;
}
