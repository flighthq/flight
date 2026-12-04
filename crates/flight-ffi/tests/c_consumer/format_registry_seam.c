/* Strict C use of the spritesheet and bitmap font format registries through their state seams. A
 * format kind crosses as C text: it is read for the call only, NULL and invalid UTF-8 are refused,
 * and lookups by an unknown or unregistered kind return NULL. A returned kind is owned C text: it is
 * used as a later lookup's input and released with flight_free_string. The bitmap font registry
 * keeps its own share of the guard state it was built with. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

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
  /* A detected kind is owned text that names the format it detected. */
  char *detected =
      flight_detect_spritesheet_format(sheets, "{\"meta\": {\"app\": \"https://www.aseprite.org/\"}}");
  ok &= check(detected != NULL && strcmp(detected, "Aseprite") == 0, "detected spritesheet kind");
  void *detected_entry = flight_get_spritesheet_format(sheets, detected);
  ok &= check(detected_entry != NULL, "a detected kind looks up its own format");
  flight_free_spritesheet_format_entry_arc(detected_entry);
  flight_free_string(detected);
  ok &= check(flight_detect_spritesheet_format(sheets, "plain text") == NULL, "no detected kind");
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
  void *packer_lookup = flight_get_spritesheet_format(sheets, "TexturePacker");
  ok &= check(packer_lookup != NULL, "other kinds stay registered");
  flight_free_spritesheet_format_entry_arc(packer_lookup);
  /* Registration clones the Arc. The caller can release its handle immediately and the registry
   * keeps the entry alive under the new kind. A NULL entry is refused without changing it. */
  void *packer = flight_clone_texture_packer_spritesheet_format_entry();
  ok &= check(packer != NULL, "built-in format entry producer");
  flight_register_spritesheet_format(sheets, "Custom", packer);
  flight_free_spritesheet_format_entry_arc(packer);
  flight_register_spritesheet_format(sheets, "Custom", NULL);
  void *custom = flight_get_spritesheet_format(sheets, "Custom");
  ok &= check(custom != NULL, "registry retains its cloned format entry");
  flight_free_spritesheet_format_entry_arc(custom);
  flight_unregister_spritesheet_format(sheets, "Custom");
  ok &= check(flight_get_spritesheet_format(sheets, "Custom") == NULL,
              "the cloned custom entry unregisters cleanly");
  flight_free_spritesheet_format_registry(sheets);

  /* The registry shares the guard state, so the caller's handle is released first. */
  ok &= check(flight_clone_bm_font_text_format_entry(NULL) == NULL,
              "NULL bitmap font guard state is refused");
  void *guards = flight_create_bitmap_font_guard_state();
  void *text_entry = flight_clone_bm_font_text_format_entry(guards);
  ok &= check(text_entry != NULL, "built-in bitmap font entry producer");
  void *fonts = flight_create_bitmap_font_format_registry(guards);
  flight_free_bitmap_font_guard_state_ref(guards);
  static const uint8_t binary[] = {66, 77, 70, 3};
  char *read_kind = flight_read_bitmap_font_format_kind((void *)binary, sizeof binary);
  char *detected_kind = flight_detect_bitmap_font_format(fonts, (void *)binary, sizeof binary);
  ok &= check(read_kind != NULL && strcmp(read_kind, "BmFontBinary") == 0 &&
                  detected_kind != NULL && strcmp(detected_kind, read_kind) == 0,
              "read and detected bitmap font kinds");
  void *binary_entry = flight_get_bitmap_font_format(fonts, read_kind);
  ok &= check(binary_entry != NULL, "a read kind looks up its own format");
  flight_free_bitmap_font_format_entry(binary_entry);
  flight_free_string(detected_kind);
  flight_free_string(read_kind);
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
  /* Registration clones the Arc. Both the guard handle and caller's Arc handle can be released;
   * the registry keeps the behavior-bearing entry alive and invokes its detector under Custom. */
  flight_register_bitmap_font_format(fonts, "Custom", text_entry);
  flight_free_bitmap_font_format_entry_arc(text_entry);
  flight_register_bitmap_font_format(fonts, "Custom", NULL);
  static const uint8_t text_font[] = "info face=\"Test\" size=16\n";
  char *custom_kind =
      flight_detect_bitmap_font_format(fonts, (void *)text_font, sizeof text_font - 1);
  ok &= check(custom_kind != NULL && strcmp(custom_kind, "Custom") == 0,
              "registry invokes its cloned bitmap font entry");
  flight_free_string(custom_kind);
  void *custom_font = flight_get_bitmap_font_format(fonts, "Custom");
  ok &= check(custom_font != NULL, "registry retains its cloned bitmap font entry");
  flight_free_bitmap_font_format_entry(custom_font);
  flight_unregister_bitmap_font_format(fonts, "Custom");
  ok &= check(flight_get_bitmap_font_format(fonts, "Custom") == NULL,
              "the cloned bitmap font entry unregisters cleanly");
  flight_free_bitmap_font_format_registry(fonts);

  /* A kind constant is owned text too, and names a format the default atlas registry holds. */
  void *atlases = flight_create_texture_atlas_format_registry();
  char *aseprite_kind = flight_texture_atlas_format_kind_aseprite();
  ok &= check(aseprite_kind != NULL && strcmp(aseprite_kind, "aseprite") == 0, "atlas kind constant");
  void *atlas_entry = flight_get_texture_atlas_format(atlases, aseprite_kind);
  ok &= check(atlas_entry != NULL, "a kind constant looks up its format");
  flight_free_texture_atlas_format_entry_arc(atlas_entry);
  flight_free_string(aseprite_kind);
  void *aseprite_entry = flight_clone_aseprite_texture_atlas_format_entry();
  ok &= check(aseprite_entry != NULL, "built-in texture atlas entry producer");
  flight_unregister_texture_atlas_format(atlases, "aseprite");
  ok &= check(flight_get_texture_atlas_format(atlases, "aseprite") == NULL,
              "the original texture atlas kind unregisters");
  /* Registration clones the Arc. The caller releases its handle immediately and the registry
   * still invokes the behavior-bearing detector under the new kind. NULL cannot replace it. */
  flight_register_texture_atlas_format(atlases, "Custom", aseprite_entry);
  flight_free_texture_atlas_format_entry_arc(aseprite_entry);
  flight_register_texture_atlas_format(atlases, "Custom", NULL);
  char *custom_atlas_kind = flight_detect_texture_atlas_format(
      atlases, "{\"frames\":[{\"duration\":10}],\"meta\":{\"app\":\"Aseprite\"}}");
  ok &= check(custom_atlas_kind != NULL && strcmp(custom_atlas_kind, "Custom") == 0,
              "registry invokes its cloned texture atlas entry");
  flight_free_string(custom_atlas_kind);
  void *custom_atlas = flight_get_texture_atlas_format(atlases, "Custom");
  ok &= check(custom_atlas != NULL, "registry retains its cloned texture atlas entry");
  flight_free_texture_atlas_format_entry_arc(custom_atlas);
  flight_unregister_texture_atlas_format(atlases, "Custom");
  ok &= check(flight_get_texture_atlas_format(atlases, "Custom") == NULL,
              "the cloned texture atlas entry unregisters cleanly");
  flight_free_texture_atlas_format_registry(atlases);

  if (ok) {
    printf("flight-ffi format registry seam: ok\n");
  }
  return ok ? 0 : 1;
}
