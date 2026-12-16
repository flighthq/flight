/* Strict C word wrap of a RichText whose word is wider than the line. A fixed-width C measure
 * callback (8 per byte) gives a 56-wide wrap edge in a 60-wide box: seven glyphs. The overlong
 * word moves off the line holding "ab", breaks at glyph boundaries into "cdefghi" and "jklmnop",
 * and every line keeps the source indices of the text it shows. The space before the automatic
 * wrap after "ab" hangs off the line by default; with the layout's wrapped trailing whitespace set
 * to preserve (1) it stays on that line, and the explicit break before "qr" is unaffected. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static const char *const TEXT = "ab cdefghijklmnop\nqr";

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text wrap: FAILED %s\n", what);
    failures += 1;
  }
}

static float measure(void *ctx, const char *text, size_t text_len, void *format) {
  (void)ctx;
  (void)text;
  (void)format;
  return (float)text_len * 8.0f;
}

static void release_measure(void *ctx) { (void)ctx; }

static void check_line(void *layout, size_t line, size_t offset, const char *expected) {
  check(flight_get_rich_text_line_offset(layout, line) == offset, "line keeps its source offset");
  check(flight_get_rich_text_line_length(layout, line) == strlen(expected),
        "line keeps its source length");
  char *text = flight_get_rich_text_line_text(TEXT, layout, line);
  check(text != NULL && strcmp(text, expected) == 0, expected);
  flight_free_string(text);
}

int main(void) {
  void *measure_handle = flight_create_text_measure_function(measure, NULL, release_measure);
  FlightNode *rich_text = flight_create_rich_text(NULL);
  check(measure_handle != NULL && rich_text != NULL, "create measure and RichText");
  flight_set_rich_text_string(rich_text, TEXT);
  flight_set_rich_text_width(rich_text, 60.0);
  flight_set_rich_text_multiline(rich_text, true);
  flight_set_rich_text_word_wrap(rich_text, true);

  void *params = flight_build_rich_text_layout_params(rich_text, measure_handle);
  void *layout = flight_create_text_layout_result();
  check(params != NULL && layout != NULL, "build params and layout result");
  flight_compute_text_layout(layout, params);

  check(flight_get_text_layout_result_num_lines(layout) == 4, "four lines");
  check_line(layout, 0, 0, "ab");
  check_line(layout, 1, 3, "cdefghi");
  check_line(layout, 2, 10, "jklmnop");
  check_line(layout, 3, 18, "qr");

  /* Built params carry the rich text's own mode, which defaults to hang (0). */
  uint32_t mode = 7;
  check(flight_has_text_layout_params_wrapped_trailing_whitespace(params),
        "built params carry the rich text's wrapped trailing whitespace");
  check(flight_get_text_layout_params_wrapped_trailing_whitespace(params, &mode) && mode == 0,
        "the rich text's wrapped trailing whitespace defaults to hang");
  check(flight_set_text_layout_params_wrapped_trailing_whitespace(params, 1), "set preserve");
  check(flight_get_text_layout_params_wrapped_trailing_whitespace(params, &mode) && mode == 1,
        "read preserve back");
  flight_compute_text_layout(layout, params);
  check(flight_get_text_layout_result_num_lines(layout) == 4, "four preserved lines");
  check_line(layout, 0, 0, "ab ");
  check_line(layout, 1, 3, "cdefghi");
  check_line(layout, 3, 18, "qr");

  flight_free_text_layout_params(params);
  flight_free_text_layout_result_ref(layout);
  flight_free_text_measure_function(measure_handle);
  flight_free_node(rich_text);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi text wrap: ok");
  return 0;
}
