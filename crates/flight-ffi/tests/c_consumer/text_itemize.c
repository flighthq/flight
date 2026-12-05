// A C caller itemizes mixed-script text into a tagged caller-owned item list and reads each run's
// script and UTF-16 range.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "text itemize: %s\n", message);
  }
  return condition;
}

// The header declares the item getters' pointer non-const although they only read.
static bool check_item(void *items, size_t index, const char *script, size_t start, size_t end) {
  void *item = (void *)flight_vec_text_item_get(items, index);
  if (!check(item != NULL, "the item exists")) {
    return false;
  }
  char *read = flight_get_text_item_script(item);
  size_t read_start = flight_get_text_item_start(item);
  size_t read_end = flight_get_text_item_end(item);
  printf("item %zu: %s [%zu, %zu)\n", index, read ? read : "(none)", read_start, read_end);
  bool ok = read != NULL && strcmp(read, script) == 0 && read_start == start && read_end == end;
  flight_free_string(read);
  return check(ok, "the item has the expected script and range");
}

int main(void) {
  bool ok = true;
  void *format = flight_create_text_format();
  void *items = flight_vec_text_item_create();
  flight_itemize_text(items, "abc \xd7\xa9\xd7\x9c\xd7\x95\xd7\x9d", format, NULL);
  ok &= check(flight_vec_text_item_len(items) == 2, "Latin then Hebrew itemize into two runs");
  ok &= check_item(items, 0, "Latn", 0, 4);
  ok &= check_item(items, 1, "Hebr", 4, 8);
  flight_itemize_text(items, "", format, NULL);
  ok &= check(flight_vec_text_item_len(items) == 0, "empty text clears the list");
  flight_vec_text_item_free(items);
  flight_free_text_format_ref(format);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi text itemize: ok\n");
  return 0;
}
