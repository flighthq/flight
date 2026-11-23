/* Plain Vec<T> handles through the C ABI: a caller-owned usize handle filled by a consumer
 * (flight_reorder_bidi_line), read back, appended to and released; a handle of another family is
 * refused by the consumer and by every accessor of the wrong family without being read; NULL is
 * refused everywhere. Run under the sanitizers, so a leak or invalid read fails the run. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi vec handle: FAILED %s\n", what);
    failures += 1;
  }
}

static size_t usize_at(void *handle, size_t index) {
  const size_t *value = (const size_t *)flight_vec_usize_get(handle, index);
  return value == NULL ? (size_t)-1 : *value;
}

int main(void) {
  /* Embedding levels 0 0 1 1: the trailing right-to-left pair reverses, giving 0 1 3 2. */
  uint8_t levels[4] = {0, 0, 1, 1};
  void *order = flight_vec_usize_create();
  check(order != NULL, "create");
  check(flight_vec_usize_len(order) == 0, "a new handle is empty");
  flight_reorder_bidi_line(levels, 4, 0, 4, order);
  check(flight_vec_usize_len(order) == 4, "the consumer filled the handle");
  check(usize_at(order, 0) == 0 && usize_at(order, 1) == 1, "the left-to-right prefix keeps its order");
  check(usize_at(order, 2) == 3 && usize_at(order, 3) == 2, "the right-to-left pair is reversed");
  check(flight_vec_usize_get(order, 4) == NULL, "get past the end is NULL");

  size_t nine = 9;
  check(flight_vec_usize_push(order, &nine), "push copies a value");
  check(flight_vec_usize_len(order) == 5 && usize_at(order, 4) == 9, "the pushed value reads back");
  check(!flight_vec_usize_push(order, NULL), "push refuses a NULL value");
  check(flight_vec_usize_len(order) == 5, "a refused push leaves the handle unchanged");

  /* Pushing an element of the same handle copies it before the values grow, so the source
   * element may move without the copy reading freed memory. Push until the buffer reallocates. */
  for (size_t i = 0; i < 64; i += 1) {
    check(flight_vec_usize_push(order, flight_vec_usize_get(order, 1)), "push an element of the same handle");
  }
  check(flight_vec_usize_len(order) == 69, "every self-push appended");
  check(usize_at(order, 68) == 1 && usize_at(order, 5) == 1, "a self-push copies the element's value");

  /* A handle of another family is refused before it is read: the consumer writes nothing, and
   * the usize accessors see no values in it. */
  void *other = flight_vec_u8_create();
  flight_reorder_bidi_line(levels, 4, 0, 4, other);
  check(flight_vec_u8_len(other) == 0, "the consumer refuses a handle of another family");
  check(flight_vec_usize_len(other) == 0, "len refuses a handle of another family");
  check(flight_vec_usize_get(other, 0) == NULL, "get refuses a handle of another family");
  check(!flight_vec_usize_push(other, &nine), "push refuses a handle of another family");
  flight_vec_usize_free(other);
  check(flight_vec_u8_len(other) == 0, "free ignores a handle of another family");
  flight_vec_u8_free(other);

  check(flight_vec_usize_len(NULL) == 0 && flight_vec_usize_get(NULL, 0) == NULL, "NULL reads nothing");
  check(!flight_vec_usize_push(NULL, &nine), "push refuses NULL");
  flight_reorder_bidi_line(levels, 4, 0, 4, NULL);
  flight_vec_usize_free(NULL);
  flight_vec_usize_free(order);

  if (failures == 0) {
    printf("flight-ffi vec handle: ok\n");
  }
  return failures == 0 ? 0 : 1;
}
