/* Builds easePiecewise from C through an EasingSegment record list: an In-Power(2) segment of
 * weight 1 and an Out-Power(2) segment of weight 3 split [0,1] at 0.25, so the same local midpoint
 * reads 0.25 in the first segment and 0.75 in the second. Unweighted segments split evenly. The
 * segment handles are released before the curve is built, so the list owns its copies. NULL, empty
 * and non-positive-weight inputs return NULL instead of reaching the SDK. Every handle is released
 * once. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi easing piecewise: FAILED %s\n", what);
    failures += 1;
  }
}

static bool near(float actual, float expected) { return fabsf(actual - expected) < 1e-5f; }

/* A segment list of In-Power(2) then Out-Power(2); a NaN weight leaves that weight absent. */
static void *create_segments(float first_weight, float second_weight) {
  void *ease_in = flight_ease_in_power(2.0f);
  void *ease_out = flight_ease_out_power(2.0f);
  void *first = flight_create_easing_segment(ease_in);
  void *second = flight_create_easing_segment(ease_out);
  if (!isnan(first_weight)) {
    flight_set_easing_segment_weight(first, first_weight);
  }
  if (!isnan(second_weight)) {
    flight_set_easing_segment_weight(second, second_weight);
  }
  void *list = flight_create_easing_segment_list();
  bool pushed = flight_push_easing_segment_list(list, first) &&
                flight_push_easing_segment_list(list, second);
  flight_free_easing_segment(second);
  flight_free_easing_segment(first);
  flight_free_easing_function(ease_out);
  flight_free_easing_function(ease_in);
  if (!pushed) {
    flight_free_easing_segment_list(list);
    return NULL;
  }
  return list;
}

static void *create_piecewise(void *list) {
  return flight_ease_piecewise(flight_get_easing_segment_list_data(list),
                               flight_get_easing_segment_list_length(list));
}

int main(void) {
  void *weighted = create_segments(1.0f, 3.0f);
  check(weighted != NULL && flight_get_easing_segment_list_length(weighted) == 2,
        "two weighted segments are listed");
  void *curve = create_piecewise(weighted);
  check(curve != NULL, "the weighted curve is built");
  check(near(flight_evaluate_easing_function(curve, 0.0f), 0.0f), "the curve starts at 0");
  check(near(flight_evaluate_easing_function(curve, 0.125f), 0.25f),
        "the first segment's midpoint is In-Power(2) at 0.5");
  check(near(flight_evaluate_easing_function(curve, 0.25f), 1.0f),
        "the first segment ends at its own end value");
  check(near(flight_evaluate_easing_function(curve, 0.625f), 0.75f),
        "the second segment's midpoint is Out-Power(2) at 0.5");
  check(near(flight_evaluate_easing_function(curve, 1.0f), 1.0f), "the curve ends at 1");
  check(near(flight_evaluate_easing_function(curve, 2.0f), 1.0f),
        "input past the range clamps to the last segment's end");

  void *even = create_segments(NAN, NAN);
  void *even_curve = create_piecewise(even);
  check(even_curve != NULL, "unweighted segments build a curve");
  check(near(flight_evaluate_easing_function(even_curve, 0.25f), 0.25f) &&
            near(flight_evaluate_easing_function(even_curve, 0.75f), 0.75f),
        "unweighted segments split the range evenly");

  /* Refused inputs never reach the SDK's throwing preconditions. */
  void *empty = flight_create_easing_segment_list();
  check(flight_get_easing_segment_list_data(empty) == NULL, "an empty list lends no data");
  check(create_piecewise(empty) == NULL, "an empty list builds no curve");
  check(flight_ease_piecewise(NULL, 2) == NULL, "NULL segments build no curve");
  void *zero = create_segments(0.0f, 0.0f);
  check(create_piecewise(zero) == NULL, "zero total weight builds no curve");
  void *negative = create_segments(1.0f, -2.0f);
  check(negative != NULL, "a negative weight list is built");
  check(create_piecewise(negative) == NULL, "a negative total weight builds no curve");
  check(flight_create_easing_segment(NULL) == NULL, "NULL ease creates no segment");
  check(isnan(flight_evaluate_easing_function(NULL, 0.5f)), "NULL ease evaluates to NaN");

  flight_free_easing_segment_list(negative);
  flight_free_easing_segment_list(zero);
  flight_free_easing_segment_list(empty);
  flight_free_easing_function(even_curve);
  flight_free_easing_segment_list(even);
  flight_free_easing_function(curve);
  flight_free_easing_segment_list(weighted);
  flight_free_easing_segment(NULL);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi easing piecewise: ok");
  return 0;
}
