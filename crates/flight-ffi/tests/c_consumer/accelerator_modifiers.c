/* Accelerator modifiers mapped from C. An accelerator parses into its canonical modifier list, and
 * each modifier resolves and labels against an explicit platform: CommandOrControl becomes Meta (⌘)
 * on the Apple platforms, macOS and iOS, and Control elsewhere. No backend supplies a platform capability here, so an absent one
 * reads as Unknown and never stands in for a real platform. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

/* ShortcutModifier and PlatformName discriminants, in declaration order. */
enum { ALT = 0, COMMAND_OR_CONTROL = 1, CONTROL = 2, META = 3, SHIFT = 4, SUPER = 5 };
enum { WEB = 0, WINDOWS = 1, MACOS = 2, LINUX = 3, IOS = 4, ANDROID = 5, UNKNOWN = 6 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi accelerator modifiers: FAILED %s\n", what);
    failures += 1;
  }
}

static bool modifiers_are(void *modifiers, const uint32_t *expected, size_t count) {
  bool ok = flight_vec_shortcut_modifier_len(modifiers) == count;
  for (size_t index = 0; ok && index < count; index += 1) {
    uint32_t modifier = UINT32_MAX;
    ok = flight_vec_shortcut_modifier_get(modifiers, index, &modifier) &&
         modifier == expected[index];
  }
  return ok;
}

static bool owned_text_is(char *text, const char *expected) {
  bool ok = text != NULL && strcmp(text, expected) == 0;
  if (!ok) {
    printf("got \"%s\", expected \"%s\"\n", text == NULL ? "(null)" : text, expected);
  }
  flight_free_string(text);
  return ok;
}

/* Labels every parsed modifier for the platform, joined with spaces. */
static bool labels_are(void *modifiers, uint32_t platform, const char *const *expected) {
  bool ok = true;
  for (size_t index = 0; index < flight_vec_shortcut_modifier_len(modifiers); index += 1) {
    uint32_t modifier = UINT32_MAX;
    ok = flight_vec_shortcut_modifier_get(modifiers, index, &modifier) &&
         owned_text_is(flight_get_accelerator_modifier_label(modifier, platform), expected[index]) &&
         ok;
  }
  return ok;
}

int main(void) {
  void *modifiers = flight_vec_shortcut_modifier_create();

  /* Written out of order with an alias; parsed into canonical order Alt, Shift, CommandOrControl. */
  check(flight_get_accelerator_modifiers(modifiers, "Shift+CommandOrControl+Option+K"),
        "a platform-relative accelerator parses");
  const uint32_t relative[] = {ALT, SHIFT, COMMAND_OR_CONTROL};
  check(modifiers_are(modifiers, relative, 3), "modifiers come back in canonical order");

  /* No backend supplies a platform capability: an absent one reads as Unknown in every field, never
   * as the first real platform, kind, engine or runtime. */
  uint32_t absent = flight_get_platform_name(NULL);
  check(absent == UNKNOWN, "an absent platform capability names no platform");
  check(flight_get_platform_kind(NULL) == 3 && flight_get_platform_engine(NULL) == 3 &&
            flight_get_platform_runtime(NULL) == 5,
        "an absent platform capability has an unknown kind, engine and runtime");
  check(flight_resolve_command_or_control_modifier(absent) == CONTROL,
        "an unknown platform resolves CommandOrControl to Control");

  check(flight_resolve_command_or_control_modifier(MACOS) == META,
        "macOS resolves CommandOrControl to Meta");
  check(flight_resolve_command_or_control_modifier(IOS) == META,
        "iOS resolves CommandOrControl to Meta");
  const uint32_t others[] = {WEB, WINDOWS, LINUX, ANDROID};
  for (size_t index = 0; index < 4; index += 1) {
    check(flight_resolve_command_or_control_modifier(others[index]) == CONTROL,
          "every non-Apple platform resolves CommandOrControl to Control");
  }

  const char *const mac_labels[] = {"⌥", "⇧", "⌘"};
  check(labels_are(modifiers, MACOS, mac_labels), "macOS labels the modifiers as symbols");
  check(labels_are(modifiers, IOS, mac_labels), "iOS labels the modifiers as symbols");
  const char *const windows_labels[] = {"Alt", "Shift", "Ctrl"};
  check(labels_are(modifiers, WINDOWS, windows_labels), "Windows labels the modifiers as words");
  check(labels_are(modifiers, absent, windows_labels),
        "an absent platform labels like any non-Apple platform");

  check(owned_text_is(flight_format_accelerator_for_display("Shift+CommandOrControl+Option+K", MACOS),
                      "⌥⇧⌘K"),
        "macOS displays the chord as joined symbols");
  check(owned_text_is(flight_format_accelerator_for_display("Shift+CommandOrControl+Option+K", IOS),
                      "⌥⇧⌘K"),
        "iOS displays the chord as joined symbols");
  check(owned_text_is(flight_format_accelerator_for_display("Shift+CommandOrControl+Option+K", LINUX),
                      "Alt+Shift+Ctrl+K"),
        "Linux displays the chord as plus-joined words");

  /* Fixed modifiers never resolve: Cmd is Meta and Win is Super on every platform. */
  check(flight_get_accelerator_modifiers(modifiers, "Cmd+Win+Ctrl+A"),
        "an accelerator of fixed modifiers parses");
  const uint32_t fixed[] = {CONTROL, META, SUPER};
  check(modifiers_are(modifiers, fixed, 3), "aliases parse to Control, Meta, Super");
  const char *const fixed_windows[] = {"Ctrl", "Win", "Super"};
  check(labels_are(modifiers, WINDOWS, fixed_windows), "Windows labels Meta as Win");
  const char *const fixed_mac[] = {"⌃", "⌘", "⌘"};
  check(labels_are(modifiers, MACOS, fixed_mac), "macOS labels Meta and Super as Command");

  /* A rejected chord leaves the caller's list as it was. */
  check(!flight_get_accelerator_modifiers(modifiers, "Ctrl+Control+K") &&
            !flight_get_accelerator_modifiers(modifiers, "Shift") &&
            modifiers_are(modifiers, fixed, 3),
        "a duplicate modifier or missing key preserves the list");
  check(owned_text_is(flight_format_accelerator_for_display("Shift", MACOS), ""),
        "an invalid chord displays as empty text");
  check(!flight_get_accelerator_modifiers(modifiers, NULL), "a NULL accelerator is refused");

  check(flight_get_accelerator_modifiers(modifiers, "F5") && modifiers_are(modifiers, NULL, 0),
        "a bare key clears the list");
  flight_vec_shortcut_modifier_free(modifiers);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi accelerator modifiers: ok\n");
  return 0;
}
