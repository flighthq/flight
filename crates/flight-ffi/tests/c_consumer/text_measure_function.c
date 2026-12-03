/* A retained C TextMeasureFunction drives a real RichText layout. The callback receives exact
 * length-delimited UTF-8 and a canonical TextFormat snapshot that expires on return. Clones held
 * by TextLayoutParams share one callback context, released after the last clone disappears. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct MeasureProbe {
  int calls;
  int releases;
  bool saw_source_fragment;
  void *last_format;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text measure function: FAILED %s\n", what);
    failures += 1;
  }
}

static float measure(void *ctx, const char *text, size_t text_len, void *format) {
  struct MeasureProbe *probe = ctx;
  check(text != NULL || text_len == 0, "callback receives a valid byte slice");
  check(format != NULL, "callback receives a format snapshot");
  check(flight_get_text_format_ascent(format) == 20.0f,
        "callback format uses the RichText default size");
  for (size_t offset = 0; text_len > 0 && offset + text_len <= 5; offset += 1) {
    if (memcmp(text, "hello" + offset, text_len) == 0) {
      probe->saw_source_fragment = true;
    }
  }
  probe->last_format = format;
  probe->calls += 1;
  return (float)text_len * 8.0f;
}

static void release_measure(void *ctx) {
  struct MeasureProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  struct MeasureProbe probe = {0};
  check(flight_create_text_measure_function(NULL, &probe, release_measure) == NULL,
        "NULL callback creates no handle");
  check(probe.releases == 0, "NULL callback retains no context");

  void *measure_handle =
      flight_create_text_measure_function(measure, &probe, release_measure);
  check(measure_handle != NULL, "create retained callback value");

  FlightNode *rich_text = flight_create_rich_text(NULL);
  check(rich_text != NULL, "create RichText");
  flight_set_rich_text_string(rich_text, "hello");
  void *format = flight_get_rich_text_default_text_format(rich_text);
  check(format != NULL && flight_set_text_format_size(format, 20.0f),
        "set RichText default format size");
  flight_free_text_format_ref(format);

  void *params = flight_build_rich_text_layout_params(rich_text, measure_handle);
  check(params != NULL, "real RichText consumer clones the callback");
  flight_free_text_measure_function(measure_handle);
  check(probe.releases == 0, "freeing one handle keeps the params clone alive");

  void *result = flight_create_text_layout_result();
  check(result != NULL, "create layout result");
  flight_compute_text_layout(result, params);
  check(probe.calls > 0 && probe.saw_source_fragment,
        "layout invokes the C callback with a source-text fragment");
  check(flight_get_text_layout_result_text_width(result) > 0.0f,
        "callback measurement reaches the layout result");
  check(probe.last_format != NULL &&
            flight_get_text_format_ascent(probe.last_format) == 0.0f,
        "callback-scoped format token is revoked on return");

  flight_free_text_layout_params(params);
  check(probe.releases == 1, "last callback clone releases the context exactly once");
  flight_free_text_layout_result_ref(result);
  flight_free_node(rich_text);
  check(probe.releases == 1, "later teardown does not release twice");

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi text measure function: ok");
  return 0;
}
