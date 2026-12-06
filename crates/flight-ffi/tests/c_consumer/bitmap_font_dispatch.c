/* A bitmap font format registered from C under a vendor kind is the one a registry dispatches to:
 * the built-in BmFontText entry, cloned into a caller handle and registered as "VendorFnt", parses
 * BMFont text by that kind once a C page resolver supplies the declared page, and stops once
 * unregistered. The dispatched font then drives a bitmap text whose missing-glyph guard, installed
 * from C, receives exactly the codepoints the font lacks, once each and in text order, during
 * layout; clearing the guard releases its context once and stops the reports. The resolver
 * context is released with the parse options. Every handle is released once. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static char FNT[] =
    "info face=\"Test\" size=32 unicode=1\n"
    "common lineHeight=32 base=26 scaleW=64 scaleH=64 pages=1 packed=0\n"
    "page id=0 file=\"test_0.png\"\n"
    "chars count=2\n"
    "char id=65 x=0 y=0 width=6 height=8 xoffset=0 yoffset=0 xadvance=8 page=0 chnl=15\n"
    "char id=66 x=8 y=0 width=6 height=8 xoffset=0 yoffset=0 xadvance=8 page=0 chnl=15\n";

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi bitmap font dispatch: FAILED %s\n", what);
    failures += 1;
  }
}

struct PageResolver {
  void *atlas;
  int calls;
  bool file_matched;
  int releases;
};

static void *resolve_page(void *ctx, int32_t page_id, const char *file) {
  struct PageResolver *resolver = ctx;
  resolver->calls += 1;
  resolver->file_matched = page_id == 0 && strcmp(file, "test_0.png") == 0;
  return page_id == 0 ? resolver->atlas : NULL;
}

static void release_resolver(void *ctx) {
  struct PageResolver *resolver = ctx;
  resolver->releases += 1;
}

struct MissingGlyphs {
  uint32_t codepoints[8];
  int count;
  int releases;
};

static void record_missing(void *ctx, uint32_t codepoint) {
  struct MissingGlyphs *missing = ctx;
  if (missing->count < 8) {
    missing->codepoints[missing->count] = codepoint;
  }
  missing->count += 1;
}

static void release_missing(void *ctx) {
  struct MissingGlyphs *missing = ctx;
  missing->releases += 1;
}

static void *parse(void *registry, const char *kind, void *options) {
  return flight_parse_bitmap_font(registry, (uint8_t *)FNT, sizeof FNT - 1, kind, options, NULL);
}

static void check_missing_glyphs(void *font) {
  void *glyph_source = flight_create_glyph_source_from_bitmap_font(font);
  FlightNode *text = flight_create_bitmap_text(glyph_source);
  void *text_guards = flight_create_bitmap_text_guard_state();
  struct MissingGlyphs missing = {{0}, 0, 0};
  flight_set_bitmap_text_missing_glyph_guard(text_guards, record_missing, &missing, release_missing);

  flight_set_bitmap_text_text(text, "AxByA");
  flight_update_bitmap_text(text, text_guards);
  check(missing.count == 2 && missing.codepoints[0] == 'x' && missing.codepoints[1] == 'y',
        "the guard receives each codepoint the dispatched font lacks, in text order");
  check(flight_get_bitmap_text_line_count(text) == 1, "the present glyphs still lay out");

  flight_set_bitmap_text_text(text, "ABAB");
  flight_update_bitmap_text(text, text_guards);
  check(missing.count == 2, "a text without missing glyphs reports nothing");

  flight_set_bitmap_text_missing_glyph_guard(text_guards, NULL, &missing, release_missing);
  check(missing.releases == 1, "clearing the guard releases its context once");
  flight_set_bitmap_text_text(text, "zz");
  flight_update_bitmap_text(text, text_guards);
  check(missing.count == 2, "a cleared guard reports nothing");

  flight_free_bitmap_text_guard_state(text_guards);
  flight_free_node(text);
  flight_free_glyph_source_ref(glyph_source);
  check(missing.releases == 1, "the guard context is released exactly once");
}

int main(void) {
  void *font_guards = flight_create_bitmap_font_guard_state();
  void *registry = flight_create_bitmap_font_format_registry(font_guards);
  check(font_guards != NULL && registry != NULL, "a bitmap font registry is created");

  struct PageResolver resolver = {flight_create_texture_atlas(), 0, false, 0};
  void *options = flight_create_bitmap_font_parse_options();
  check(parse(registry, "BmFontText", options) == NULL,
        "without a page resolver no glyph's page resolves");
  check(flight_set_bitmap_font_parse_options_page_resolver(options, resolve_page, &resolver,
                                                           release_resolver),
        "the page resolver is set");
  check(!flight_set_bitmap_font_parse_options_page_resolver(NULL, resolve_page, &resolver,
                                                            release_resolver),
        "NULL options are refused");

  check(parse(registry, "VendorFnt", options) == NULL, "an unregistered kind dispatches nowhere");
  void *entry = flight_clone_bm_font_text_format_entry(font_guards);
  check(entry != NULL, "the built-in BmFontText entry is cloned");
  flight_register_bitmap_font_format(registry, "VendorFnt", entry);
  flight_free_bitmap_font_format_entry_arc(entry);
  void *font = parse(registry, "VendorFnt", options);
  check(font != NULL && resolver.calls == 1 && resolver.file_matched,
        "the vendor kind dispatches, after its handle is freed, and resolves the declared page");
  void *metrics = flight_get_bitmap_font_metrics(font);
  check(metrics != NULL && flight_get_glyph_metrics_ascent(metrics) == 26.0f &&
            flight_get_glyph_metrics_descent(metrics) == 6.0f,
        "the dispatched entry parsed this text's metrics");
  flight_free_glyph_metrics(metrics);

  flight_register_bitmap_font_format(registry, NULL, NULL);
  flight_register_bitmap_font_format(NULL, "Other", NULL);
  check(parse(registry, "Other", options) == NULL, "refused registrations add nothing");
  flight_unregister_bitmap_font_format(registry, "VendorFnt");
  check(parse(registry, "VendorFnt", options) == NULL,
        "an unregistered vendor kind no longer dispatches");

  check_missing_glyphs(font);

  check(resolver.releases == 0, "the options keep the resolver context");
  flight_free_bitmap_font_parse_options(options);
  check(resolver.releases == 1, "releasing the options releases the resolver context once");
  flight_free_bitmap_font_ref(font);
  flight_free_texture_atlas_ref(resolver.atlas);
  flight_free_bitmap_font_format_registry(registry);
  flight_free_bitmap_font_guard_state_ref(font_guards);

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi bitmap font dispatch: ok");
  return 0;
}
