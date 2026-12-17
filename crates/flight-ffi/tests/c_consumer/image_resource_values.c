/* Image resource values from C. A failure built from a FlightError cause carries its message and
 * error name, one built from a null cause carries its JavaScript string and no name. A compressed
 * resource built from a C texture container and payload is a texture source of the compressed kind
 * whose size is the container's, and it outlives its inputs. Same-origin checks follow the
 * context's origin: scheme, host and port must match, relative and protocol-relative URLs resolve
 * against the page first, and data: and blob: URLs are always same-origin. Every handle is
 * released once. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi image resource values: FAILED %s\n", what);
    failures += 1;
  }
}

static bool take_equal(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  if (!equal) {
    printf("got: %s, expected: %s\n", text == NULL ? "(null)" : text, expected);
  }
  flight_free_string(text);
  return equal;
}

enum { ERROR_KIND_TYPE_ERROR = 5 };

static void check_failures(void) {
  void *cause = flight_create_flight_error_unknown(ERROR_KIND_TYPE_ERROR, "decoder rejected the bytes");
  check(cause != NULL, "a TypeError cause is created");
  void *failure = flight_create_image_resource_failure(cause);
  flight_free_unknown(cause);
  check(failure != NULL &&
            flight_get_image_resource_failure_kind(failure) ==
                flight_get_image_resource_failure_kind_error(),
        "a failure built from an error is an Error failure");
  check(take_equal(flight_get_image_resource_failure_message(failure), "decoder rejected the bytes"),
        "the failure carries the error's message after its cause is freed");
  check(flight_has_image_resource_failure_name(failure) &&
            take_equal(flight_get_image_resource_failure_name(failure), "TypeError"),
        "the failure carries the error's kind as its name");
  flight_free_image_resource_failure_ref(failure);

  void *null_cause = flight_create_null_unknown();
  void *null_failure = flight_create_image_resource_failure(null_cause);
  flight_free_unknown(null_cause);
  check(take_equal(flight_get_image_resource_failure_message(null_failure), "null") &&
            !flight_has_image_resource_failure_name(null_failure),
        "a null cause becomes the message \"null\" with no name");
  flight_free_image_resource_failure_ref(null_failure);

  check(flight_create_image_resource_failure(NULL) == NULL, "a NULL cause builds no failure");
  check(flight_create_flight_error_unknown(99, "x") == NULL &&
            flight_create_flight_error_unknown(ERROR_KIND_TYPE_ERROR, NULL) == NULL,
        "an unknown error kind or a NULL message builds no cause");
}

static void check_compressed(void) {
  static uint8_t blocks[16] = {0xff, 0xff, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0, 0, 0, 0, 0, 0};
  void *container = flight_create_texture_container("bc1");
  flight_set_texture_container_width(container, 8);
  flight_set_texture_container_height(container, 4);
  flight_set_texture_container_depth(container, 1);
  flight_set_texture_container_mip_levels(container, 1);
  flight_set_texture_container_layers(container, 1);
  flight_set_texture_container_faces(container, 1);
  void *payload = flight_create_uint8_array_ref(blocks, sizeof blocks);
  void *data = flight_create_compressed_image_data(container, payload);
  flight_free_texture_container(container);
  flight_free_uint8_array_ref(payload);
  void *resource = flight_create_compressed_image_resource(data);
  flight_free_compressed_image_data_arc(data);
  check(resource != NULL, "a compressed resource is built from C container data");

  void *source = flight_compressed_image_resource_as_texture_source(resource);
  flight_free_compressed_image_resource_ref(resource);
  void *texture = flight_create_texture(NULL);
  check(flight_get_texture_width__texture(texture) == -1, "a texture without a source has no size");
  flight_set_texture_source__texture(texture, source);
  flight_free_texture_source_ref(source);
  char *kind = flight_get_texture_source_kind__texture(texture);
  char *expected_kind = flight_get_compressed_image_texture_source_kind();
  check(kind != NULL && expected_kind != NULL && strcmp(kind, expected_kind) == 0,
        "the texture's source is of the compressed image kind");
  flight_free_string(expected_kind);
  flight_free_string(kind);
  check(flight_get_texture_width__texture(texture) == 8 &&
            flight_get_texture_height__texture(texture) == 4,
        "the compressed source has the container's size after its inputs are freed");
  void *bitmap = flight_create_bitmap(3, 7, 0x11223344);
  source = flight_bitmap_as_texture_source(bitmap);
  flight_free_bitmap_ref(bitmap);
  flight_set_texture_source__texture(texture, source);
  flight_free_texture_source_ref(source);
  check(flight_get_texture_width__texture(texture) == 3 &&
            flight_get_texture_height__texture(texture) == 7,
        "replacing the source updates both dimensions without resolving a GPU texture");
  flight_set_texture_source__texture(texture, NULL);
  check(flight_get_texture_width__texture(texture) == -1 &&
            flight_get_texture_height__texture(texture) == -1,
        "clearing the source clears both dimensions");
  flight_free_texture_ref(texture);
  check(flight_create_compressed_image_resource(NULL) == NULL, "NULL data builds no resource");
}

static void check_origins(void) {
  void *context = flight_create_image_url_origin_context("https://example.com/app/index.html",
                                                         "https://example.com");
  check(context != NULL, "an origin context is created");
  check(flight_is_image_url_same_origin("https://example.com/images/a.png", context),
        "an absolute URL on the page's origin is same-origin");
  check(!flight_is_image_url_same_origin("https://cdn.example.com/a.png", context),
        "another host is cross-origin");
  check(!flight_is_image_url_same_origin("http://example.com/a.png", context),
        "another scheme is cross-origin");
  check(!flight_is_image_url_same_origin("https://example.com:8443/a.png", context),
        "another port is cross-origin");
  check(flight_is_image_url_same_origin("images/a.png", context),
        "a relative URL resolves against the page");
  check(!flight_is_image_url_same_origin("//other.test/a.png", context),
        "a protocol-relative URL to another host is cross-origin");
  check(flight_is_image_url_same_origin("data:image/png;base64,AA==", context) &&
            flight_is_image_url_same_origin("blob:https://other.test/1234", context),
        "data: and blob: URLs are same-origin");
  check(!flight_is_image_url_same_origin("https://example.com/a.png", NULL) &&
            !flight_is_image_url_same_origin(NULL, context),
        "NULL inputs are not same-origin");
  flight_free_image_url_origin_context(context);
}

int main(void) {
  check_failures();
  check_compressed();
  check_origins();
  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi image resource values: ok");
  return 0;
}
