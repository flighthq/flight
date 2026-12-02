/* Strict C use of the spritesheet and bitmap font format registries through their state seams. A
 * format kind crosses as C text: it is read for the call only, NULL and invalid UTF-8 are refused,
 * and lookups by an unknown or unregistered kind return NULL. The bitmap font registry keeps its own
 * share of the guard state it was built with. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi format registry seam: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;

  void *sheets = flight_create_spritesheet_format_registry();
  char kind[] = "Aseprite";
  void *aseprite = flight_get_spritesheet_format(sheets, kind);
  ok &= check(aseprite != NULL, "a built-in spritesheet kind is found by its text");
  flight_free_spritesheet_format_entry_arc(aseprite);
  ok &= check(flight_get_spritesheet_format(sheets, "Nope") == NULL, "an unknown kind is absent");
  ok &= check(flight_get_spritesheet_format(sheets, NULL) == NULL &&
                  flight_get_spritesheet_format(sheets, "\xff") == NULL,
              "NULL and invalid UTF-8 kinds are refused");
  flight_unregister_spritesheet_format(sheets, kind);
  ok &= check(flight_get_spritesheet_format(sheets, "Aseprite") == NULL,
              "an unregistered kind is absent");
  void *packer = flight_get_spritesheet_format(sheets, "TexturePacker");
  ok &= check(packer != NULL, "other kinds stay registered");
  flight_free_spritesheet_format_entry_arc(packer);
  flight_free_spritesheet_format_registry(sheets);

  /* The registry shares the guard state, so the caller's handle is released first. */
  void *guards = flight_create_bitmap_font_guard_state();
  void *fonts = flight_create_bitmap_font_format_registry(guards);
  flight_free_bitmap_font_guard_state_ref(guards);
  void *text = flight_get_bitmap_font_format(fonts, "BmFontText");
  ok &= check(text != NULL, "a built-in bitmap font kind is found by its text");
  flight_free_bitmap_font_format_entry(text);
  flight_unregister_bitmap_font_format(fonts, "BmFontText");
  flight_unregister_bitmap_font_format(fonts, NULL);
  ok &= check(flight_get_bitmap_font_format(fonts, "BmFontText") == NULL,
              "an unregistered bitmap font kind is absent");
  void *json = flight_get_bitmap_font_format(fonts, "BmFontJson");
  ok &= check(json != NULL, "other bitmap font kinds stay registered");
  flight_free_bitmap_font_format_entry(json);
  flight_free_bitmap_font_format_registry(fonts);

  if (ok) {
    printf("flight-ffi format registry seam: ok\n");
  }
  return ok ? 0 : 1;
}
