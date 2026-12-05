#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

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

  /* The public constructor accepts only a source and resolver lent by the same live host. */
  void *constructor_source = flight_get_wgpu_image_host_source(first, resource);
  void *resolver = flight_get_wgpu_image_host_resolver_state(first);
  CHECK(constructor_source != NULL && resolver != NULL);
  void *recreated = flight_create_image_resource(constructor_source, resolver);
  CHECK(recreated != NULL && !flight_is_image_resource_empty(recreated));
  flight_free_wgpu_image_host_source(constructor_source);
  void *recreated_capture = flight_capture_bitmap_from_image_resource(readback, recreated);
  CHECK(recreated_capture != NULL);
  CHECK(flight_get_bitmap_pixel(recreated_capture, 0, 0) == UINT32_C(0x12345678));
  CHECK(flight_get_bitmap_pixel(recreated_capture, 1, 0) == UINT32_C(0x90abcdef));
  flight_free_bitmap_ref(recreated_capture);
  flight_free_image_resource_ref(recreated);

  /* Compressed metadata and bytes retain their exact allocations after all input handles leave. */
  const uint8_t bc1_block[8] = {0x00, 0xf8, 0xe0, 0x07, 0x00, 0x55, 0xaa, 0xff};
  void *container = flight_create_texture_container("bc1");
  void *payload = flight_create_uint8_array_ref((void *)bc1_block, sizeof(bc1_block));
  CHECK(container != NULL && payload != NULL);
  CHECK(flight_set_texture_container_width(container, 4) == 4);
  CHECK(flight_set_texture_container_height(container, 4) == 4);
  CHECK(flight_set_texture_container_depth(container, 1) == 1);
  CHECK(flight_set_texture_container_mip_levels(container, 1) == 1);
  CHECK(flight_set_texture_container_layers(container, 1) == 1);
  CHECK(flight_set_texture_container_faces(container, 1) == 1);
  void *compressed = flight_create_compressed_image_data(container, payload);
  CHECK(compressed != NULL);
  flight_free_texture_container(container);
  flight_free_uint8_array_ref(payload);
  void *compressed_resource = flight_create_compressed_image_resource(compressed);
  CHECK(compressed_resource != NULL);
  flight_free_compressed_image_data_arc(compressed);
  void *compressed_source =
      flight_compressed_image_resource_as_texture_source(compressed_resource);
  CHECK(compressed_source != NULL);
  flight_free_compressed_image_resource_ref(compressed_resource);
  void *texture = flight_create_texture(NULL);
  CHECK(texture != NULL);
  flight_set_texture_source__texture(texture, compressed_source);
  flight_free_texture_source_ref(compressed_source);
  CHECK(flight_get_texture_width__texture(texture) == 4);
  CHECK(flight_get_texture_height__texture(texture) == 4);
  flight_free_texture_ref(texture);

  /* The failure owns its serialized cause after the Unknown handle is released. */
  void *null_cause = flight_create_null_unknown();
  CHECK(null_cause != NULL);
  void *failure = flight_create_image_resource_failure(null_cause);
  CHECK(failure != NULL);
  flight_free_unknown(null_cause);
  CHECK(flight_get_image_resource_failure_kind(failure) ==
        flight_get_image_resource_failure_kind_error());
  char *failure_message = flight_get_image_resource_failure_message(failure);
  CHECK(failure_message != NULL && strcmp(failure_message, "null") == 0);
  CHECK(!flight_has_image_resource_failure_name(failure));
  flight_free_string(failure_message);
  flight_free_image_resource_failure_ref(failure);

  /* Origin checks use an explicit caller-owned browser context, never process globals. */
  void *origin = flight_create_image_url_origin_context("https://example.com/a/b",
                                                        "https://example.com");
  CHECK(origin != NULL);
  CHECK(flight_is_image_url_same_origin("../image.png", origin));
  CHECK(flight_is_image_url_same_origin("https://example.com/c", origin));
  CHECK(flight_is_image_url_same_origin("data:image/png;base64,AA==", origin));
  CHECK(!flight_is_image_url_same_origin("https://example.net/image.png", origin));
  char *href = flight_get_image_url_origin_context_href(origin);
  char *origin_text = flight_get_image_url_origin_context_origin(origin);
  CHECK(href != NULL && strcmp(href, "https://example.com/a/b") == 0);
  CHECK(origin_text != NULL && strcmp(origin_text, "https://example.com") == 0);
  flight_free_string(href);
  flight_free_string(origin_text);
  flight_free_image_url_origin_context(origin);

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
  CHECK(flight_create_image_resource(source, resolver) == NULL);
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
