// A C caller builds the format/data items of an atomic multi-format clipboard write and collects
// copies of them in a ClipboardWriteItem list whose data and length are the item array
// flight_write_clipboard reads. A write without a formats capability completes at once, false
// with an owned refusal, and the items stay intact.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct completion {
  int calls;
  bool value;
  bool has_error;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "clipboard write items: %s\n", message);
  }
  return condition;
}

static bool text_is(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return equal;
}

static void on_written(void *ctx, bool value, char *error) {
  struct completion *completion = ctx;
  completion->calls++;
  completion->value = value;
  completion->has_error = error != NULL;
  flight_free_string(error);
}

static void *create_item(const char *format, const char *data) {
  void *item = flight_create_clipboard_write_item();
  if (!flight_set_clipboard_write_item_format(item, format) ||
      !flight_set_clipboard_write_item_data(item, data)) {
    flight_free_clipboard_write_item(item);
    return NULL;
  }
  return item;
}

static bool check_items(void) {
  bool ok = true;
  void *empty = flight_create_clipboard_write_item();
  ok &= check(text_is(flight_get_clipboard_write_item_format(empty), "") &&
                  text_is(flight_get_clipboard_write_item_data(empty), ""),
              "a new item has an empty format and empty data");
  flight_free_clipboard_write_item(empty);

  void *html = create_item("text/html", "<b>flight</b>");
  void *plain = create_item("text/plain", "flight");
  ok &= check(html != NULL && plain != NULL, "items take a format and data");
  ok &= check(text_is(flight_get_clipboard_write_item_format(html), "text/html") &&
                  text_is(flight_get_clipboard_write_item_data(html), "<b>flight</b>"),
              "an item reads back its format and data");
  ok &= check(!flight_set_clipboard_write_item_format(NULL, "text/plain") &&
                  flight_get_clipboard_write_item_format(NULL) == NULL,
              "a NULL item is refused");

  void *items = flight_create_clipboard_write_item_list();
  ok &= check(flight_get_clipboard_write_item_list_length(items) == 0 &&
                  flight_get_clipboard_write_item_list_data(items) == NULL,
              "a new list is empty");
  ok &= check(flight_push_clipboard_write_item_list(items, html) &&
                  flight_push_clipboard_write_item_list(items, plain),
              "the list takes copies of both items");
  ok &= check(!flight_push_clipboard_write_item_list(items, NULL) &&
                  flight_get_clipboard_write_item_list_length(items) == 2,
              "a NULL item is not pushed");

  flight_set_clipboard_write_item_data(html, "changed");
  flight_free_clipboard_write_item(html);
  flight_free_clipboard_write_item(plain);
  void *first = flight_get_clipboard_write_item_list_data(items);
  ok &= check(text_is(flight_get_clipboard_write_item_format(first), "text/html") &&
                  text_is(flight_get_clipboard_write_item_data(first), "<b>flight</b>"),
              "the list holds its own copies, untouched by later edits or frees");

  struct completion written = {0};
  flight_write_clipboard(NULL, first, flight_get_clipboard_write_item_list_length(items),
                         on_written, &written);
  ok &= check(written.calls == 1 && !written.value && written.has_error,
              "a write without a formats capability completes once, false with a refusal");
  ok &= check(text_is(flight_get_clipboard_write_item_data(
                          flight_get_clipboard_write_item_list_data(items)),
                      "<b>flight</b>"),
              "a refused write leaves the items intact");
  flight_free_clipboard_write_item_list(items);
  return ok;
}

int main(void) {
  if (!check_items()) {
    return 1;
  }
  printf("flight-ffi clipboard write items: ok\n");
  return 0;
}
