/* Strict C reading of single-value enums back through their generated readers. A value C built
 * from a variant constructor reports its variant index, and only the reader of that variant returns
 * its payload: a scalar through out, text as an owned copy. A dialog result C can only build as
 * Cancelled reads as Cancelled with no selection; a selected result, with its file handles, comes
 * only from a host dialog. NULL reads as no value. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi enum payload readers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *frame = flight_create_timeline_frame_arg_from_frame(7);
  int32_t frame_value = 0;
  ok &= check(flight_get_timeline_frame_arg_variant(frame) == 0, "a frame arg is variant 0");
  ok &= check(flight_get_timeline_frame_arg_frame(frame, &frame_value) && frame_value == 7,
              "the frame payload reads back");
  ok &= check(flight_get_timeline_frame_arg_label(frame) == NULL, "a frame arg has no label");
  ok &= check(flight_get_timeline_frame_arg_frame(frame, NULL),
              "a NULL out still reports the variant and writes nothing");

  void *label = flight_create_timeline_frame_arg_from_label("intro");
  char *text = flight_get_timeline_frame_arg_label(label);
  ok &= check(flight_get_timeline_frame_arg_variant(label) == 1, "a label arg is variant 1");
  ok &= check(text != NULL && strcmp(text, "intro") == 0, "the label payload is an owned copy");
  int32_t untouched = -5;
  ok &= check(!flight_get_timeline_frame_arg_frame(label, &untouched) && untouched == -5,
              "another variant's reader writes nothing");
  flight_free_string(text);

  ok &= check(flight_get_timeline_frame_arg_variant(NULL) == -1 &&
                  !flight_get_timeline_frame_arg_frame(NULL, &untouched) &&
                  flight_get_timeline_frame_arg_label(NULL) == NULL,
              "NULL reads as no value");

  void *cancelled = flight_create_file_open_dialog_result_from_cancelled();
  ok &= check(flight_get_file_open_dialog_result_variant(cancelled) == 1, "a cancelled result");
  ok &= check(flight_get_file_open_dialog_result_selected(cancelled) == NULL,
              "a cancelled result has no selection");

  flight_free_file_open_dialog_result(cancelled);
  flight_free_timeline_frame_arg(label);
  flight_free_timeline_frame_arg(frame);
  if (ok) {
    printf("flight-ffi enum payload readers: ok\n");
  }
  return ok ? 0 : 1;
}
