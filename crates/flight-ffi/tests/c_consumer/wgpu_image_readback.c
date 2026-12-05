#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                      \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

enum {
  BITMAP_READBACK_OK = 0,
  BITMAP_READBACK_EMPTY_SIZE = 1,
  BITMAP_READBACK_NO_CANVAS = 3,
};

int main(void) {
  FlightWgpuImageHost *first = flight_create_wgpu_image_host();
  FlightWgpuImageHost *second = flight_create_wgpu_image_host();
  CHECK(first != NULL && second != NULL);
  void *image = flight_get_wgpu_image_host_capability(first);
  void *readback = flight_get_wgpu_image_host_bitmap_readback_capability(first);
  void *foreign_readback = flight_get_wgpu_image_host_bitmap_readback_capability(second);
  CHECK(image != NULL && readback != NULL && foreign_readback != NULL);
  CHECK(flight_get_wgpu_image_host_bitmap_readback_capability(first) == readback);

  void *input = flight_create_bitmap(2, 1, 0);
  CHECK(input != NULL);
  flight_set_bitmap_pixel(input, 0, 0, UINT32_C(0x12345678));
  flight_set_bitmap_pixel(input, 1, 0, UINT32_C(0x90abcdef));
  void *resource = flight_create_image_resource_from_bitmap(image, input);
  CHECK(resource != NULL);
  flight_free_bitmap_ref(input);

  /* The resource owns the exact host source independently of its caller-owned input. */
  void *captured = flight_capture_bitmap_from_image_resource(readback, resource);
  CHECK(captured != NULL);
  CHECK(flight_get_bitmap_pixel(captured, 0, 0) == UINT32_C(0x12345678));
  CHECK(flight_get_bitmap_pixel(captured, 1, 0) == UINT32_C(0x90abcdef));
  CHECK(flight_capture_bitmap_from_image_resource(foreign_readback, resource) == NULL);

  void *source = flight_get_wgpu_image_host_source(first, resource);
  CHECK(source != NULL);
  CHECK(flight_get_wgpu_image_host_source(second, resource) == NULL);

  void *explanation = flight_explain_bitmap_readback(readback, source, 2, 1);
  CHECK(explanation != NULL);
  CHECK(flight_get_bitmap_readback_explanation_readable(explanation));
  CHECK(flight_get_bitmap_readback_explanation_reason(explanation) == BITMAP_READBACK_OK);
  flight_free_bitmap_readback_explanation(explanation);

  void *exact = flight_create_bitmap_from_image_source(readback, source, 2, 1);
  CHECK(exact != NULL);
  CHECK(flight_get_bitmap_pixel(exact, 0, 0) == UINT32_C(0x12345678));
  CHECK(flight_get_bitmap_pixel(exact, 1, 0) == UINT32_C(0x90abcdef));
  CHECK(flight_get_bitmap_pixel_channel(exact, 0, 0, flight_get_image_channel_red()) == 0x12);
  CHECK(flight_get_bitmap_pixel_channel(exact, 1, 0, flight_get_image_channel_alpha()) == 0xef);

  void *scaled = flight_create_bitmap_from_image_source(readback, source, 4, 2);
  CHECK(scaled != NULL);
  CHECK(flight_get_bitmap_pixel(scaled, 0, 1) == UINT32_C(0x12345678));
  CHECK(flight_get_bitmap_pixel(scaled, 1, 0) == UINT32_C(0x12345678));
  CHECK(flight_get_bitmap_pixel(scaled, 2, 1) == UINT32_C(0x90abcdef));
  CHECK(flight_get_bitmap_pixel(scaled, 3, 0) == UINT32_C(0x90abcdef));

  void *empty = flight_explain_bitmap_readback(readback, source, 0, 1);
  CHECK(empty != NULL);
  CHECK(!flight_get_bitmap_readback_explanation_readable(empty));
  CHECK(flight_get_bitmap_readback_explanation_reason(empty) == BITMAP_READBACK_EMPTY_SIZE);
  CHECK(flight_create_bitmap_from_image_source(readback, source, 0, 1) == NULL);
  flight_free_bitmap_readback_explanation(empty);

  void *foreign = flight_explain_bitmap_readback(foreign_readback, source, 2, 1);
  CHECK(foreign != NULL);
  CHECK(!flight_get_bitmap_readback_explanation_readable(foreign));
  CHECK(flight_get_bitmap_readback_explanation_reason(foreign) == BITMAP_READBACK_NO_CANVAS);
  CHECK(flight_create_bitmap_from_image_source(foreign_readback, source, 2, 1) == NULL);
  flight_free_bitmap_readback_explanation(foreign);

  flight_destroy_wgpu_image_host(first);
  CHECK(flight_is_wgpu_image_host_destroyed(first));
  CHECK(flight_get_wgpu_image_host_capability(first) == NULL);
  CHECK(flight_get_wgpu_image_host_bitmap_readback_capability(first) == NULL);
  CHECK(flight_get_wgpu_image_host_source(first, resource) == NULL);
  CHECK(flight_capture_bitmap_from_image_resource(readback, resource) == NULL);
  CHECK(flight_create_bitmap_from_image_source(readback, source, 2, 1) == NULL);
  CHECK(flight_explain_bitmap_readback(readback, source, 2, 1) == NULL);
  CHECK(!flight_is_image_resource_empty(resource));

  flight_free_bitmap_ref(captured);
  flight_free_bitmap_ref(scaled);
  flight_free_bitmap_ref(exact);
  flight_free_wgpu_image_host_source(source);
  flight_free_image_resource_ref(resource);
  flight_destroy_wgpu_image_host(second);
  puts("flight-ffi WGPU image readback: ok");
  return 0;
}
