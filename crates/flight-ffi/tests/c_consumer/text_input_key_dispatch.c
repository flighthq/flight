/* dispatchTextInputKeyDown and dispatchSelectableRichTextKeyDown from C, through the managers the
 * SDK's own input wiring feeds. Keyboard data is authored field by field. A focused editable rich
 * text deletes with Backspace, moves its caret with ArrowLeft, pastes the supplied clipboard text,
 * selects all and copies the selection to the caller's callback. A focused selectable rich text
 * selects all and copies. Each copy callback context is released once per call; a blurred manager
 * ignores keys. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi text input key dispatch: FAILED %s\n", what);
    failures += 1;
  }
}

struct copied {
  char text[64];
  int copies;
  int releases;
};

static void on_copy(void *context, const char *text, size_t length) {
  struct copied *copied = context;
  size_t kept = length < sizeof copied->text - 1 ? length : sizeof copied->text - 1;
  memcpy(copied->text, text, kept);
  copied->text[kept] = '\0';
  copied->copies += 1;
}

static void release_copied(void *context) {
  ((struct copied *)context)->releases += 1;
}

static void *key(const char *name, bool command) {
  void *data = flight_create_text_input_keyboard_data();
  flight_set_input_keyboard_data_key(data, name);
  flight_set_input_keyboard_data_ctrl_key(data, command);
  return data;
}

static bool press(void *manager, const char *name, bool command, const char *clipboard,
                  struct copied *copied) {
  void *data = key(name, command);
  bool handled = flight_dispatch_text_input_key_down(manager, data, clipboard, on_copy, copied,
                                                     release_copied);
  flight_free_input_keyboard_data(data);
  return handled;
}

static bool text_is(FlightNode *node, const char *expected) {
  char *text = flight_get_rich_text_text(node);
  bool ok = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return ok;
}

static void text_input(void) {
  FlightNode *field = flight_create_rich_text(NULL);
  check(flight_set_rich_text_text(field, "hello"), "the field takes its text");
  void *state = flight_enable_text_input(field, NULL);
  check(state != NULL, "the field becomes editable");
  flight_free_text_input_state_ref(state);
  void *manager = flight_create_text_input_manager();
  struct copied copied = {{0}, 0, 0};
  check(!press(manager, "Backspace", false, NULL, &copied), "an unfocused manager ignores keys");
  check(copied.releases == 1, "an ignored key still releases the copy context once");

  flight_focus_text_input(manager, field);
  flight_set_text_input_selection(field, 5, 5);
  check(press(manager, "Backspace", false, NULL, &copied) && text_is(field, "hell"),
        "Backspace deletes the character before the caret");
  check(press(manager, "ArrowLeft", false, NULL, &copied) &&
            flight_get_text_input_caret_index(field) == 3,
        "ArrowLeft moves the caret back one character");
  check(press(manager, "v", true, "XY", &copied) && text_is(field, "helXYl") &&
            flight_get_text_input_caret_index(field) == 5,
        "the command-V paste inserts the clipboard text at the caret");
  check(press(manager, "a", true, NULL, &copied) &&
            flight_get_text_input_selection_begin_index(field) == 0 &&
            flight_get_text_input_selection_end_index(field) == 6,
        "command-A selects the whole text");
  check(press(manager, "c", true, NULL, &copied) && copied.copies == 1 &&
            strcmp(copied.text, "helXYl") == 0,
        "command-C copies the selection to the caller");
  check(text_is(field, "helXYl"), "copying leaves the text unchanged");
  check(copied.releases == 6, "every dispatch releases its copy context once");

  flight_blur_text_input(manager);
  check(!press(manager, "Backspace", false, NULL, &copied) && text_is(field, "helXYl"),
        "a blurred manager ignores keys");
  flight_free_text_input_manager_ref(manager);
  flight_free_node(field);
}

static void selectable_rich_text(void) {
  FlightNode *label = flight_create_rich_text(NULL);
  check(flight_set_rich_text_text(label, "world"), "the label takes its text");
  void *manager = flight_create_selectable_rich_text_manager();
  struct copied copied = {{0}, 0, 0};
  void *select_all = key("a", true);
  void *copy = key("c", true);
  void *plain = key("x", false);
  check(!flight_dispatch_selectable_rich_text_key_down(manager, select_all, on_copy, &copied,
                                                       release_copied),
        "an unfocused selectable manager ignores keys");

  flight_focus_selectable_rich_text(manager, label);
  char *selected = flight_get_selectable_rich_text_selection_text(manager);
  check(selected != NULL && selected[0] == '\0', "nothing starts selected");
  flight_free_string(selected);
  check(flight_dispatch_selectable_rich_text_key_down(manager, select_all, on_copy, &copied,
                                                      release_copied),
        "command-A is handled");
  selected = flight_get_selectable_rich_text_selection_text(manager);
  check(selected != NULL && strcmp(selected, "world") == 0, "command-A selects the whole text");
  flight_free_string(selected);
  check(flight_dispatch_selectable_rich_text_key_down(manager, copy, on_copy, &copied,
                                                      release_copied) &&
            copied.copies == 1 && strcmp(copied.text, "world") == 0,
        "command-C copies the selection to the caller");
  check(!flight_dispatch_selectable_rich_text_key_down(manager, plain, on_copy, &copied,
                                                       release_copied),
        "a key without a command is not handled");
  check(copied.releases == 4, "every dispatch releases its copy context once");

  flight_blur_selectable_rich_text(manager);
  check(!flight_dispatch_selectable_rich_text_key_down(manager, copy, on_copy, &copied,
                                                       release_copied) &&
            copied.copies == 1,
        "a blurred selectable manager ignores keys");
  flight_free_input_keyboard_data(plain);
  flight_free_input_keyboard_data(copy);
  flight_free_input_keyboard_data(select_all);
  flight_free_selectable_rich_text_manager_ref(manager);
  flight_free_node(label);
}

int main(void) {
  text_input();
  selectable_rich_text();
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi text input key dispatch: ok\n");
  return 0;
}
