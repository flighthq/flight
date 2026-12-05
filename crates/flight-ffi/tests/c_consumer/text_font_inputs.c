// A C caller reads a WOFF font it built (one zlib-compressed table) through the SDK's DEFLATE
// decompressor, checks its table checksums, builds a static bitmap font from glyph and page data,
// and enables the bitmap font, glyph atlas and text label guards with clocks whose contexts are
// released exactly once.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define TABLE_LENGTH 64u

// BitmapFontGlyphExplanationReason discriminants, in declaration order.
enum { GLYPH_EMPTY = 0, GLYPH_MISSING = 1, GLYPH_NO_PAGES = 2, GLYPH_OK = 3 };

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "text font inputs: %s\n", message);
  }
  return condition;
}

static void put_u32(uint8_t *out, uint32_t value) {
  out[0] = (uint8_t)(value >> 24);
  out[1] = (uint8_t)(value >> 16);
  out[2] = (uint8_t)(value >> 8);
  out[3] = (uint8_t)value;
}

static void put_u16(uint8_t *out, uint16_t value) {
  out[0] = (uint8_t)(value >> 8);
  out[1] = (uint8_t)value;
}

// A WOFF with one 'test' table of TABLE_LENGTH 0x01 bytes, stored zlib-compressed, with the given
// stored checksum. Returns the total length written into woff.
static size_t build_woff(uint8_t *woff, size_t capacity, uint32_t stored_checksum) {
  uint8_t table[TABLE_LENGTH];
  memset(table, 1, sizeof table);
  void *compressed = flight_compress_deflate_zlib(table, sizeof table);
  size_t compressed_length = flight_compress_deflate_zlib_result_len(compressed);
  size_t total = 44 + 20 + compressed_length;
  if (total > capacity) {
    flight_compress_deflate_zlib_result_free(compressed);
    return 0;
  }
  memset(woff, 0, total);
  put_u32(woff, 0x774F4646u);          // signature 'wOFF'
  put_u32(woff + 4, 0x00010000u);      // TrueType flavor
  put_u32(woff + 8, (uint32_t)total);  // length
  put_u16(woff + 12, 1);               // numTables
  put_u32(woff + 16, 12 + 16 + TABLE_LENGTH);
  uint8_t *record = woff + 44;
  put_u32(record, 0x74657374u);  // 'test'
  put_u32(record + 4, 64);       // offset
  put_u32(record + 8, (uint32_t)compressed_length);
  put_u32(record + 12, TABLE_LENGTH);
  put_u32(record + 16, stored_checksum);
  for (size_t i = 0; i < compressed_length; i++) {
    woff[64 + i] = *(const uint8_t *)flight_compress_deflate_zlib_result_get(compressed, i);
  }
  flight_compress_deflate_zlib_result_free(compressed);
  return total;
}

static bool check_woff(void) {
  bool ok = true;
  // Sixteen big-endian words of 0x01010101.
  const uint32_t checksum = 0x10101010u;
  uint8_t woff[256];
  size_t length = build_woff(woff, sizeof woff, checksum);
  ok &= check(length > 64 && length < 64 + TABLE_LENGTH, "the table is stored compressed");
  void *decompressor = flight_create_deflate_decompressor();

  void *font = flight_read_woff_font(woff, length, decompressor, NULL);
  ok &= check(font != NULL && flight_read_woff_font_result_len(font) == 12 + 16 + TABLE_LENGTH,
              "the WOFF unpacks into one sfnt table through the decompressor");
  if (font != NULL) {
    const uint8_t *first = flight_read_woff_font_result_get(font, 12 + 16);
    ok &= check(first != NULL && *first == 1, "the inflated table bytes follow the directory");
    flight_read_woff_font_result_free(font);
  }

  void *mismatches = flight_read_woff_checksum_mismatches(woff, length, decompressor);
  ok &= check(flight_read_woff_checksum_mismatches_result_len(mismatches) == 0,
              "a correct stored checksum matches the inflated table");
  flight_read_woff_checksum_mismatches_result_free(mismatches);
  length = build_woff(woff, sizeof woff, checksum + 1);
  mismatches = flight_read_woff_checksum_mismatches(woff, length, decompressor);
  ok &= check(flight_read_woff_checksum_mismatches_result_len(mismatches) == 1,
              "a wrong stored checksum is reported");
  flight_read_woff_checksum_mismatches_result_free(mismatches);

  woff[64] ^= 0xFF;
  woff[65] ^= 0xFF;
  void *diagnostics = flight_create_import_diagnostic_list();
  ok &= check(flight_read_woff_font(woff, length, decompressor, diagnostics) == NULL,
              "a corrupt compressed table reads no font");
  char *kind = flight_get_import_diagnostic_list_kind(diagnostics, 0);
  ok &= check(kind != NULL && strcmp(kind, "woff.decompression-failed") == 0,
              "the failed inflate is reported as a diagnostic");
  flight_free_string(kind);
  flight_destroy_import_diagnostic_list(diagnostics);
  flight_free_decompressor(decompressor);
  return ok;
}

// Explains codepoint in font and checks its reason, renderability and width.
static bool check_glyph(void *font, uint32_t codepoint, uint32_t reason, bool renderable,
                        uint32_t width, const char *message) {
  void *explanation = flight_explain_bitmap_font_glyph(font, codepoint);
  bool ok = check(explanation != NULL &&
                      flight_get_bitmap_font_glyph_explanation_reason(explanation) == reason &&
                      flight_get_bitmap_font_glyph_explanation_renderable(explanation) == renderable &&
                      flight_get_bitmap_font_glyph_explanation_glyph_width(explanation) == width,
                  message);
  flight_free_bitmap_font_glyph_explanation(explanation);
  return ok;
}

static bool check_bitmap_font(void) {
  bool ok = true;
  void *guards = flight_create_bitmap_font_guard_state();
  void *glyph = flight_create_bitmap_font_glyph_data('A');
  flight_set_bitmap_font_glyph_data_width(glyph, 8);
  flight_set_bitmap_font_glyph_data_height(glyph, 8);
  flight_set_bitmap_font_glyph_data_advance(glyph, 9.0f);
  flight_set_bitmap_font_glyph_data_page(glyph, 0);

  void *data = flight_create_bitmap_font_data(NULL);
  ok &= check(flight_push_bitmap_font_data_glyph(data, glyph) &&
                  !flight_push_bitmap_font_data_glyph(NULL, glyph) &&
                  !flight_push_bitmap_font_data_glyph(data, NULL),
              "a glyph is copied into the font data; NULL pushes nothing");
  void *font = flight_create_bitmap_font(guards, data);
  ok &= check(font != NULL, "a font is built from data without pages");
  ok &= check_glyph(font, 'A', GLYPH_NO_PAGES, false, 8, "a glyph without pages cannot render");
  flight_free_bitmap_font_ref(font);

  void *atlas = flight_create_texture_atlas();
  ok &= check(flight_push_bitmap_font_data_page(data, atlas), "the atlas becomes page 0");
  font = flight_create_bitmap_font(guards, data);
  ok &= check_glyph(font, 'A', GLYPH_OK, true, 8, "the glyph on page 0 renders at its width");
  ok &= check_glyph(font, 'B', GLYPH_MISSING, false, 0, "a codepoint the data never named has no glyph");
  flight_free_bitmap_font_ref(font);

  flight_free_texture_atlas_ref(atlas);
  flight_free_bitmap_font_data(data);
  flight_free_bitmap_font_glyph_data(glyph);
  flight_free_bitmap_font_guard_state_ref(guards);
  return ok;
}

struct clock_context {
  int releases;
};

static double clock_now(void *ctx) {
  (void)ctx;
  return 1234.0;
}

static void release_clock(void *ctx) {
  struct clock_context *context = ctx;
  context->releases += 1;
}

static bool check_guards(void) {
  bool ok = true;
  void *log_state = flight_create_log_state();

  struct clock_context font_clock = {0};
  void *font_guards = flight_create_bitmap_font_guard_state();
  flight_enable_bitmap_font_guards(font_guards, log_state, clock_now, &font_clock, release_clock);
  ok &= check(font_clock.releases == 0, "the bitmap font guards keep their clock");
  flight_free_bitmap_font_guard_state_ref(font_guards);
  ok &= check(font_clock.releases == 1, "freeing the guard state releases the font clock once");

  struct clock_context atlas_clock = {0};
  void *rasterizer = flight_allocate_stub_glyph_rasterizer_backend();
  void *options = flight_create_glyph_atlas_options(rasterizer);
  void *atlas = flight_create_glyph_atlas(options);
  flight_free_glyph_atlas_options(options);
  flight_enable_glyph_atlas_guards(atlas, log_state, clock_now, &atlas_clock, release_clock);
  ok &= check(atlas_clock.releases == 0, "the glyph atlas guards keep their clock");
  flight_free_glyph_atlas_ref(atlas);
  ok &= check(atlas_clock.releases == 1, "freeing the atlas releases the atlas clock once");
  flight_free_host_glyph_rasterizer_capability(rasterizer);

  struct clock_context label_clock = {0};
  void *context = flight_create_text_layout_context();
  flight_enable_text_label_guards(context, log_state, clock_now, &label_clock, release_clock);
  ok &= check(label_clock.releases == 0, "the text label guards keep their clock");
  flight_disable_text_label_guards(context);
  ok &= check(label_clock.releases == 1, "disabling the text label guards releases the clock once");
  flight_free_text_layout_context_ref(context);
  ok &= check(label_clock.releases == 1, "nothing is released twice");

  flight_free_log_state_ref(log_state);
  return ok;
}

int main(void) {
  bool ok = check_woff();
  ok &= check_bitmap_font();
  ok &= check_guards();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi text font inputs: ok\n");
  return 0;
}
