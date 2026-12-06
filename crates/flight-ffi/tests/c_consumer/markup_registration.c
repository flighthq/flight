/* Markup registrations made from C change what the SDK parses. A custom <loud> tag means nothing
 * until the built-in bold handler is registered under it, then reads as bold, case-insensitively;
 * registering a handler under the standard <i> tag replaces italic. Refused registrations change
 * nothing. A class-style map authored from C styles <span class="..."> runs: an italic "aside"
 * class, edited live to bold after registration, removed again, and exact-case only. Registering a
 * second map replaces the first, whose later edits no longer apply. Every handle is released once. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi markup registration: FAILED %s\n", what);
    failures += 1;
  }
}

static void *registry;
static void *guards;

/* Parses markup through the registry and checks the SDK's formatted result. */
static bool formats_as(const char *markup, const char *expected) {
  void *content = flight_parse_text_markup(markup, registry, guards);
  char *formatted = content == NULL ? NULL : flight_format_text_markup(content);
  bool equal = formatted != NULL && strcmp(formatted, expected) == 0;
  if (!equal) {
    printf("%s formatted as %s, expected %s\n", markup, formatted == NULL ? "(null)" : formatted,
           expected);
  }
  flight_free_string(formatted);
  flight_free_rich_text_content(content);
  return equal;
}

static void *format_with(bool bold, bool italic) {
  void *format = flight_create_text_format();
  if (bold) {
    flight_set_text_format_bold(format, true);
  }
  if (italic) {
    flight_set_text_format_italic(format, true);
  }
  return format;
}

static void check_tags(void) {
  check(formats_as("<loud>x</loud>", "x"), "an unregistered tag adds no formatting");
  check(formats_as("<i>x</i>", "<i>x</i>"), "the standard italic tag reads as italic");

  void *bold = flight_clone_bold_markup_tag_handler();
  flight_register_markup_tag(registry, "loud", bold);
  check(formats_as("<loud>x</loud>", "<b>x</b>"), "the registered custom tag reads as bold");
  check(formats_as("<LOUD>x</LOUD>", "<b>x</b>"), "custom tag names match case-insensitively");

  flight_register_markup_tag(registry, "i", bold);
  check(formats_as("<i>x</i>", "<b>x</b>"), "registering under a standard tag replaces it");
  flight_free_markup_tag_handler(bold);
  check(formats_as("<loud>x</loud>", "<b>x</b>"), "the registry keeps its own handler copy");

  flight_register_markup_tag(registry, "quiet", NULL);
  flight_register_markup_tag(registry, NULL, NULL);
  flight_register_markup_tag(NULL, "quiet", NULL);
  check(formats_as("<quiet>x</quiet>", "x"), "refused registrations change nothing");
}

static void check_classes(void) {
  void *first = flight_create_markup_class_styles();
  void *italic = format_with(false, true);
  check(flight_set_markup_class_style(first, "aside", italic), "an italic aside class is set");
  flight_free_text_format_ref(italic);
  check(formats_as("<span class=\"aside\">x</span>", "x"), "an unregistered map styles nothing");

  flight_register_markup_class_styles(registry, first);
  check(formats_as("<span class=\"aside\">x</span>", "<i>x</i>"), "the registered class styles the span");
  check(formats_as("<span class=\"Aside\">x</span>", "x"), "class names match exactly");

  void *bold = format_with(true, false);
  check(flight_set_markup_class_style(first, "aside", bold), "the aside class is replaced");
  check(formats_as("<span class=\"aside\">x</span>", "<b>x</b>"),
        "an edit after registration is read live");
  check(flight_remove_markup_class_style(first, "aside") &&
            !flight_remove_markup_class_style(first, "aside"),
        "the class is removed once");
  check(formats_as("<span class=\"aside\">x</span>", "x"), "a removed class styles nothing");

  void *second = flight_create_markup_class_styles();
  check(flight_set_markup_class_style(second, "aside", bold), "a second map styles aside bold");
  flight_register_markup_class_styles(registry, second);
  void *late = format_with(false, true);
  flight_set_markup_class_style(first, "aside", late);
  check(formats_as("<span class=\"aside\">x</span>", "<b>x</b>"),
        "the second map replaces the first, whose later edits no longer apply");

  check(!flight_set_markup_class_style(NULL, "aside", bold) &&
            !flight_set_markup_class_style(second, NULL, bold) &&
            !flight_set_markup_class_style(second, "aside", NULL) &&
            !flight_remove_markup_class_style(NULL, "aside"),
        "NULL maps, names and formats are refused");

  flight_free_text_format_ref(late);
  flight_free_text_format_ref(bold);
  flight_free_text_format_record_ref(second);
  flight_free_text_format_record_ref(first);
  check(formats_as("<span class=\"aside\">x</span>", "<b>x</b>"),
        "the registry keeps the registered map alive");
}

int main(void) {
  registry = flight_create_markup_tag_registry();
  guards = flight_create_text_markup_guard_state();
  flight_register_standard_markup_tags(registry);
  check(registry != NULL && guards != NULL, "a standard markup registry is created");

  check_tags();
  check_classes();

  flight_free_text_markup_guard_state(guards);
  flight_free_markup_tag_registry(registry);
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi markup registration: ok");
  return 0;
}
