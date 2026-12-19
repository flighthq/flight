/* Strict-C proof that Bitmap byte-sized enums cross by validated discriminant, not Rust pointers. */

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi bitmap enum carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *bitmap = flight_create_bitmap(2, 1, 0x000000ff);
  void *shared = flight_share_bitmap(bitmap);
  flight_free_bitmap_ref(bitmap);
  void *left = flight_create_bitmap_region(shared, 0, 0, 1, 1);
  void *right = flight_create_bitmap_region(shared, 1, 0, 1, 1);
  ok &= check(shared != NULL && left != NULL && right != NULL, "create shared regions");

  flight_fill_bitmap_rectangle(left, 0x112233ff);
  flight_fill_bitmap_rectangle(right, 0xaabbccff);
  ok &= check(flight_get_bitmap_width(shared) == 2 && flight_get_bitmap_height(shared) == 1,
              "bitmap dimensions");
  void *histogram = flight_get_bitmap_histogram(left);
  ok &= check(histogram != NULL &&
                  flight_get_bitmap_histogram_bin(histogram, flight_get_image_channel_red(), 17) == 1 &&
                  flight_get_bitmap_histogram_bin(histogram, flight_get_image_channel_alpha(), 255) == 1 &&
                  flight_get_bitmap_histogram_bin(histogram, flight_get_image_channel_green(), 256) == 0,
              "histogram channel bins and bounds");
  flight_free_bitmap_histogram(histogram);
  flight_copy_bitmap_channel(left, flight_get_image_channel_red(), right,
                             flight_get_image_channel_green());
  ok &= check(flight_get_bitmap_pixel_channel(shared, 0, 0,
                                               flight_get_image_channel_red()) == 0xbb,
              "copy channel accepts byte-enum discriminants");

  flight_composite_bitmap_region(left, right, flight_get_bitmap_composite_mode_copy());
  ok &= check(flight_get_bitmap_pixel_channel(shared, 0, 0,
                                               flight_get_image_channel_blue()) == 0xcc,
              "region composite accepts the copy-mode discriminant");

  uint8_t pixels[4] = {0x10, 0x20, 0x30, 0xff};
  flight_composite_bitmap_pixels(left, pixels, sizeof pixels,
                                 flight_get_bitmap_composite_mode_copy());
  ok &= check(flight_get_bitmap_pixel_channel(shared, 0, 0,
                                               flight_get_image_channel_green()) == 0x20,
              "pixel composite accepts the copy-mode discriminant");

  flight_free_bitmap_region(right);
  flight_free_bitmap_region(left);
  flight_free_bitmap_ref(shared);
  if (!ok) {
    return 1;
  }
  printf("flight-ffi bitmap enum carriers: ok\n");
  return 0;
}
