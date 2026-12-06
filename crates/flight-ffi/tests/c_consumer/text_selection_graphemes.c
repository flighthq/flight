/* Selection geometry and grapheme boundaries from C over real inputs. A RichText laid out with a C
 * measure (8 px per byte) yields selection rectangles whose width and caret offsets follow the
 * measured advances, one rectangle per selected line of multiline text, the same rectangles for a
 * reversed range, none for an empty range, and the same rectangles through a text input's own
 * selection. Grapheme segmentation keeps multicodepoint clusters whole: a combining accent, a ZWJ
 * family emoji and a regional-indicator flag are one grapheme each, at UTF-16 offsets. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text selection graphemes: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, float expected) { return fabsf(actual - expected) < 1e-3f; }

static float measure(void *ctx, const char *text, size_t text_len, void *format) {
  (void)ctx;
  (void)text;
  (void)format;
  return (float)text_len * 8.0f;
}

/* A laid-out RichText holding text; the caller frees the node and the layout. */
static void *lay_out(FlightNode *rich_text, const char *text, bool multiline) {
  flight_set_rich_text_string(rich_text, text);
  flight_set_rich_text_multiline(rich_text, multiline);
  void *format = flight_get_rich_text_default_text_format(rich_text);
  flight_set_text_format_size(format, 20.0f);
  flight_free_text_format_ref(format);
  void *measure_handle = flight_create_text_measure_function(measure, NULL, NULL);
  void *params = flight_build_rich_text_layout_params(rich_text, measure_handle);
  flight_free_text_measure_function(measure_handle);
  void *layout = flight_create_text_layout_result();
  flight_compute_text_layout(layout, params);
  flight_free_text_layout_params(params);
  return layout;
}

static void *rect(void *rects, size_t index) { return flight_vec_text_selection_rectangle_get(rects, index); }

static void check_single_line(void) {
  FlightNode *rich_text = flight_create_rich_text(NULL);
  void *layout = lay_out(rich_text, "hello", false);
  void *rects = flight_vec_text_selection_rectangle_create();

  flight_get_rich_text_selection_rectangles(rects, 0, 1, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 1 &&
            near(flight_get_text_selection_rectangle_width(rect(rects, 0)), 8.0f),
        "one selected character is one 8 px rectangle");
  float origin_x = flight_get_text_selection_rectangle_x(rect(rects, 0));
  float origin_y = flight_get_text_selection_rectangle_y(rect(rects, 0));
  check(flight_get_text_selection_rectangle_height(rect(rects, 0)) > 0.0f,
        "the rectangle has the line height");

  flight_get_rich_text_selection_rectangles(rects, 1, 3, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 1 &&
            near(flight_get_text_selection_rectangle_x(rect(rects, 0)), origin_x + 8.0f) &&
            near(flight_get_text_selection_rectangle_width(rect(rects, 0)), 16.0f) &&
            near(flight_get_text_selection_rectangle_y(rect(rects, 0)), origin_y) &&
            flight_get_text_selection_rectangle_line_index(rect(rects, 0)) == 0,
        "selecting characters 1..3 starts one advance in and spans two advances");

  flight_get_rich_text_selection_rectangles(rects, 3, 1, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 1 &&
            near(flight_get_text_selection_rectangle_x(rect(rects, 0)), origin_x + 8.0f) &&
            near(flight_get_text_selection_rectangle_width(rect(rects, 0)), 16.0f),
        "a reversed range yields the same rectangle");
  flight_get_rich_text_selection_rectangles(rects, 2, 2, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 0, "an empty range yields none");

  /* The text input's own selection produces the same geometry. */
  void *state = flight_enable_text_input(rich_text, NULL);
  flight_set_text_input_selection(rich_text, 1, 3);
  check(flight_get_text_input_selection_begin_index(rich_text) == 1 &&
            flight_get_text_input_selection_end_index(rich_text) == 3,
        "the text input selection is 1..3");
  flight_get_text_input_selection_rectangles(rects, rich_text, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 1 &&
            near(flight_get_text_selection_rectangle_x(rect(rects, 0)), origin_x + 8.0f) &&
            near(flight_get_text_selection_rectangle_width(rect(rects, 0)), 16.0f),
        "the text input selection yields the same rectangle");
  flight_set_text_input_selection(rich_text, 4, 4);
  flight_get_text_input_selection_rectangles(rects, rich_text, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 0, "a collapsed caret yields none");
  flight_get_text_input_selection_rectangles(rects, NULL, layout);
  check(flight_vec_text_selection_rectangle_len(rects) == 0, "a NULL text input yields nothing");

  flight_free_text_input_state_ref(state);
  flight_vec_text_selection_rectangle_free(rects);
  flight_free_text_layout_result_ref(layout);
  flight_free_node(rich_text);
}

static void check_multiline(void) {
  FlightNode *rich_text = flight_create_rich_text(NULL);
  void *layout = lay_out(rich_text, "ab\ncd", true);
  void *rects = flight_vec_text_selection_rectangle_create();
  flight_get_rich_text_selection_rectangles(rects, 1, 4, layout);
  size_t count = flight_vec_text_selection_rectangle_len(rects);
  check(count == 2, "a selection across a line break yields one rectangle per line");
  if (count == 2) {
    void *first = rect(rects, 0);
    void *second = rect(rects, 1);
    check(flight_get_text_selection_rectangle_line_index(first) == 0 &&
              flight_get_text_selection_rectangle_line_index(second) == 1,
          "the rectangles name their lines in order");
    check(flight_get_text_selection_rectangle_y(second) > flight_get_text_selection_rectangle_y(first),
          "the second line's rectangle sits below the first");
    check(near(flight_get_text_selection_rectangle_width(second), 8.0f),
          "the second line selects one character");
  }
  flight_vec_text_selection_rectangle_free(rects);
  flight_free_text_layout_result_ref(layout);
  flight_free_node(rich_text);
}

static bool segment_is(void *segments, size_t index, const char *text, size_t start, size_t end) {
  void *segment = flight_vec_text_segment_get(segments, index);
  char *segment_text = flight_get_text_segment_text(segment);
  bool ok = segment_text != NULL && strcmp(segment_text, text) == 0 &&
            flight_get_text_segment_start(segment) == start && flight_get_text_segment_end(segment) == end;
  if (!ok) {
    printf("segment %zu: %s %zu..%zu\n", index, segment_text == NULL ? "(null)" : segment_text,
           flight_get_text_segment_start(segment), flight_get_text_segment_end(segment));
  }
  flight_free_string(segment_text);
  return ok;
}

static void check_graphemes(void) {
  const char *accent = "e\xcc\x81";                                                 /* e + U+0301 */
  const char *family = "\xf0\x9f\x91\xa8\xe2\x80\x8d\xf0\x9f\x91\xa9\xe2\x80\x8d\xf0\x9f\x91\xa7"; /* man ZWJ woman ZWJ girl */
  const char *flag = "\xf0\x9f\x87\xab\xf0\x9f\x87\xb7";                            /* FR */
  char text[64];
  snprintf(text, sizeof text, "%sx%s%s", accent, family, flag);

  void *segmenter = flight_get_web_text_segmenter_backend();
  void *segments = flight_vec_text_segment_create();
  flight_segment_graphemes(segments, segmenter, text, NULL);
  check(flight_vec_text_segment_len(segments) == 4, "four graphemes from nine code points");
  if (flight_vec_text_segment_len(segments) == 4) {
    check(segment_is(segments, 0, accent, 0, 2), "a combining accent stays with its base");
    check(segment_is(segments, 1, "x", 2, 3), "a plain letter is its own grapheme");
    check(segment_is(segments, 2, family, 3, 11), "a ZWJ family is one grapheme of eight UTF-16 units");
    check(segment_is(segments, 3, flag, 11, 15), "a regional-indicator pair is one flag grapheme");
  }
  flight_segment_graphemes(segments, segmenter, "", NULL);
  check(flight_vec_text_segment_len(segments) == 0, "empty text clears the vector");
  flight_segment_graphemes(segments, NULL, "x", NULL);
  check(flight_vec_text_segment_len(segments) == 0, "a NULL segmenter leaves the vector untouched");
  flight_vec_text_segment_free(segments);
}

int main(void) {
  check_single_line();
  check_multiline();
  check_graphemes();
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi text selection graphemes: ok");
  return 0;
}
