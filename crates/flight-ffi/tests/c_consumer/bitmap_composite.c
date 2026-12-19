// A C caller composites pixel buffers and regions into bitmaps and copies a channel between them,
// reading the resulting pixels back: an overlapping copy within one bitmap reads its source as it
// was before the call, a region past the bitmap's edge clips, and a pixel buffer too short for its
// region is refused without writing.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define MODE_NORMAL 0u
#define CHANNEL_RED 0u
#define CHANNEL_ALPHA 3u

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "bitmap composite: %s\n", message);
  }
  return condition;
}

// The RGBA bytes of the pixel at (x, y) of a 4x4 bitmap.
static void read_pixel(void *bitmap, int32_t x, int32_t y, uint8_t out[4]) {
  void *region = flight_create_bitmap_region(bitmap, x, y, 1, 1);
  memset(out, 0xEE, 4);
  flight_extract_bitmap_pixels(out, 4, region);
  flight_free_bitmap_region(region);
}

static bool pixel_is(void *bitmap, int32_t x, int32_t y, uint8_t r, uint8_t g, uint8_t b,
                     uint8_t a) {
  uint8_t pixel[4];
  read_pixel(bitmap, x, y, pixel);
  return pixel[0] == r && pixel[1] == g && pixel[2] == b && pixel[3] == a;
}

static void fill(uint8_t *pixels, size_t count, uint8_t r, uint8_t g, uint8_t b, uint8_t a) {
  for (size_t i = 0; i < count; i++) {
    pixels[i * 4] = r;
    pixels[i * 4 + 1] = g;
    pixels[i * 4 + 2] = b;
    pixels[i * 4 + 3] = a;
  }
}

static bool check_pixels(void *canvas) {
  bool ok = true;
  uint8_t red[2 * 2 * 4];
  fill(red, 4, 255, 0, 0, 255);
  void *top_left = flight_create_bitmap_region(canvas, 0, 0, 2, 2);
  flight_composite_bitmap_pixels(top_left, red, sizeof red - 1, MODE_NORMAL);
  ok &= check(pixel_is(canvas, 0, 0, 0, 0, 0, 0), "a buffer one byte short is refused");
  flight_composite_bitmap_pixels(top_left, red, sizeof red, MODE_NORMAL);
  ok &= check(pixel_is(canvas, 0, 0, 255, 0, 0, 255) && pixel_is(canvas, 1, 1, 255, 0, 0, 255) &&
                  pixel_is(canvas, 2, 2, 0, 0, 0, 0),
              "opaque red composites over the top-left 2x2 and nowhere else");
  flight_free_bitmap_region(top_left);

  uint8_t out[2 * 2 * 4];
  memset(out, 0x77, sizeof out);
  void *read_back = flight_create_bitmap_region(canvas, 0, 0, 2, 2);
  flight_extract_bitmap_pixels(out, sizeof out - 1, read_back);
  ok &= check(out[0] == 0x77, "an extract into a buffer one byte short writes nothing");
  flight_free_bitmap_region(read_back);
  return ok;
}

static bool check_regions(void *canvas) {
  bool ok = true;
  void *green = flight_create_bitmap(2, 2, 0);
  uint8_t green_pixels[2 * 2 * 4];
  fill(green_pixels, 4, 0, 255, 0, 255);
  void *green_all = flight_create_bitmap_region(green, 0, 0, 2, 2);
  flight_write_bitmap_pixels(green_all, green_pixels, sizeof green_pixels);
  void *bottom_right = flight_create_bitmap_region(canvas, 2, 2, 2, 2);
  flight_composite_bitmap_region(bottom_right, green_all, MODE_NORMAL);
  ok &= check(pixel_is(canvas, 3, 3, 0, 255, 0, 255) && pixel_is(canvas, 1, 1, 255, 0, 0, 255),
              "a region from another bitmap composites into the bottom-right");
  flight_free_bitmap_region(bottom_right);

  // Row 3 reads red, blue: copy (0,3)-(1,3) one pixel right within the same bitmap. Reading the
  // source as it was gives red, blue at (1,3)-(2,3); a left-to-right in-place copy would smear red.
  uint8_t row[2 * 4] = {255, 0, 0, 255, 0, 0, 255, 255};
  void *row_start = flight_create_bitmap_region(canvas, 0, 3, 2, 1);
  flight_write_bitmap_pixels(row_start, row, sizeof row);
  void *row_shifted = flight_create_bitmap_region(canvas, 1, 3, 2, 1);
  flight_composite_bitmap_region(row_shifted, row_start, MODE_NORMAL);
  ok &= check(pixel_is(canvas, 1, 3, 255, 0, 0, 255) && pixel_is(canvas, 2, 3, 0, 0, 255, 255),
              "an overlapping copy within one bitmap reads its source as it was before the call");
  flight_free_bitmap_region(row_shifted);
  flight_free_bitmap_region(row_start);

  // A 2-wide region at x = 3 of a 4-wide bitmap writes its one in-bounds column and clips the rest.
  void *edge = flight_create_bitmap_region(canvas, 3, 0, 2, 1);
  flight_composite_bitmap_region(edge, green_all, MODE_NORMAL);
  ok &= check(pixel_is(canvas, 3, 0, 0, 255, 0, 255) && pixel_is(canvas, 2, 0, 0, 0, 0, 0),
              "a region past the bitmap's right edge clips to the bitmap");
  flight_free_bitmap_region(edge);

  // The green source's alpha (255) becomes the red channel of the canvas's top-left pixel.
  void *corner = flight_create_bitmap_region(canvas, 0, 0, 1, 1);
  uint8_t black[4] = {0, 0, 0, 255};
  flight_write_bitmap_pixels(corner, black, sizeof black);
  flight_copy_bitmap_channel(corner, CHANNEL_RED, green_all, CHANNEL_ALPHA);
  ok &= check(pixel_is(canvas, 0, 0, 255, 0, 0, 255), "a channel copies from another bitmap");
  flight_free_bitmap_region(corner);

  flight_free_bitmap_region(green_all);
  flight_free_bitmap_ref(green);
  return ok;
}

// AlphaType discriminants used by flight_convert_bitmap_alpha_type.
#define ALPHA_OPAQUE 0u
#define ALPHA_PREMULTIPLIED 1u
#define ALPHA_STRAIGHT 2u

static bool check_region_alpha(void *canvas) {
  bool ok = true;
  void *source = flight_create_bitmap_region(canvas, 0, 0, 2, 1);
  void *shifted = flight_create_bitmap_region(canvas, 1, 0, 2, 1);
  void *other = flight_create_bitmap(2, 1, 0x00004040);
  void *dest = flight_create_bitmap_region(other, 0, 0, 2, 1);
  uint8_t pixels[] = {255, 128, 64, 128, 0, 128, 0, 128};
  flight_write_bitmap_pixels(source, pixels, sizeof pixels);
  flight_copy_bitmap_region_with_alpha(dest, source, ALPHA_PREMULTIPLIED);
  ok &= check(pixel_is(other, 0, 0, 128, 64, 32, 128), "premultiply to distinct output");
  flight_copy_bitmap_region_with_alpha(dest, dest, ALPHA_STRAIGHT);
  ok &= check(pixel_is(other, 0, 0, 255, 128, 64, 128), "unpremultiply in place");
  flight_copy_bitmap_region_with_alpha(shifted, source, ALPHA_OPAQUE);
  ok &= check(pixel_is(canvas, 2, 0, 0, 128, 0, 255), "opaque overlapping copy");
  flight_fill_bitmap_rectangle(source, 0x80000080);
  flight_fill_bitmap_rectangle(dest, 0x00004040);
  flight_composite_premultiplied_bitmap_region(dest, source, false);
  ok &= check(pixel_is(other, 0, 0, 128, 0, 32, 160), "premultiplied source over");
  flight_composite_premultiplied_bitmap_region(source, source, true);
  ok &= check(pixel_is(canvas, 0, 0, 192, 0, 0, 255), "opaque source over in place");
  flight_write_bitmap_pixels(source, pixels, sizeof pixels);
  flight_combine_bitmap_alpha_mask(dest, source, source);
  ok &= check(pixel_is(other, 0, 0, 255, 128, 64, 64), "multiply source and mask alpha");
  flight_combine_bitmap_alpha_mask(dest, source, dest);
  ok &= check(pixel_is(other, 0, 0, 255, 128, 64, 32), "mask aliases output");
  flight_combine_bitmap_alpha_mask(source, source, dest);
  ok &= check(pixel_is(canvas, 0, 0, 255, 128, 64, 16), "source aliases output");
  flight_combine_bitmap_alpha_mask(source, source, source);
  ok &= check(pixel_is(canvas, 0, 0, 255, 128, 64, 1), "both inputs alias output");
  flight_free_bitmap_region(dest);
  flight_free_bitmap_ref(other);
  flight_free_bitmap_region(shifted);
  flight_free_bitmap_region(source);
  return ok;
}

int main(void) {
  void *canvas = flight_create_bitmap(4, 4, 0);
  bool ok = check(canvas != NULL, "a 4x4 transparent bitmap");
  ok &= check_pixels(canvas);
  ok &= check_regions(canvas);
  ok &= check_region_alpha(canvas);
  flight_free_bitmap_ref(canvas);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi bitmap composite: ok\n");
  return 0;
}
