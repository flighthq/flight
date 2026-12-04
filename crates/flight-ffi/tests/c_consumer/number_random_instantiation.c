/* Strict-C proof for the generic random selection functions instantiated at numbers: a C random
 * callback drives pick and both shuffles over C-owned arrays, and the copying shuffle refills a
 * number list C already owns. Each shuffle keeps every item, and an empty pick is NaN. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi number random instantiation: FAILED %s\n", what);
    failures += 1;
  }
}

static double next_random(void *context) {
  unsigned *state = context;
  *state = *state * 1103515245u + 12345u;
  return (double)((*state >> 8) % 1000u) / 1000.0;
}

static double fixed_random(void *context) { return *(double *)context; }

static double sum(const double *items, size_t length) {
  double total = 0.0;
  for (size_t index = 0; index < length; index += 1) {
    total += items[index];
  }
  return total;
}

int main(void) {
  double items[4] = {1.0, 2.0, 4.0, 8.0};
  double last = 0.99;
  check(flight_pick_number(fixed_random, &last, items, 4) == 8.0, "pick reads the scaled index");
  double first = 0.0;
  check(flight_pick_number(fixed_random, &first, items, 4) == 1.0, "pick reads the first item");
  double empty = flight_pick_number(fixed_random, &first, items, 0);
  check(empty != empty, "an empty pick is NaN");
  check(flight_pick_number(NULL, NULL, items, 4) != flight_pick_number(NULL, NULL, items, 4),
        "a NULL random callback picks nothing");

  unsigned state = 7u;
  flight_shuffle_numbers_in_place(next_random, &state, items, 4);
  check(sum(items, 4) == 15.0, "an in-place shuffle keeps every item");

  void *path = flight_create_path(0);
  for (int contour = 0; contour < 3; contour += 1) {
    flight_append_path_move_to(path, 0.0, (double)contour);
    flight_append_path_line_to(path, 1.0, (double)contour);
  }
  void *numbers = flight_get_path_contour_lengths(path, 0.1);
  check(flight_get_path_contour_lengths_result_len(numbers) == 3, "the path lends three lengths");
  flight_shuffle_numbers(numbers, next_random, &state, items, 4);
  check(flight_get_path_contour_lengths_result_len(numbers) == 4, "shuffle refills the list");
  double total = 0.0;
  for (size_t index = 0; index < 4; index += 1) {
    total += *(const double *)flight_get_path_contour_lengths_result_get(numbers, index);
  }
  check(total == 15.0, "a copying shuffle keeps every item");
  flight_get_path_contour_lengths_result_free(numbers);
  flight_free_path_ref(path);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi number random instantiation: ok\n");
  return 0;
}
