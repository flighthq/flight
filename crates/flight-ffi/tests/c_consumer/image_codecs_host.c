/* Strict C coverage for the image codecs host section of the header: options, the opaque host, the
 * decode and encode capability groups it lends, production decode and encode through the SDK's
 * flight_decode_image and flight_encode_image on those lent groups, the pixels they return, the
 * operation explanations, and destruction. argv[1] is a PNG and argv[2] a JPEG of the generated
 * pattern; argv[3] holds the JPEG's RGBA pixels as the Rust API decodes them. Every call on a
 * destroyed, repeated, unknown or foreign handle must fail closed. */

#define _POSIX_C_SOURCE 200809L

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* The generated pattern's size, which the test generates the same way. */
#define WIDTH 37u
#define HEIGHT 23u
#define PIXEL_BYTES (WIDTH * HEIGHT * 4u)

static uint8_t pattern_byte(size_t index) {
  size_t pixel = index / 4u;
  size_t x = pixel % WIDTH;
  size_t y = pixel / WIDTH;
  switch (index % 4u) {
  case 0:
    return (uint8_t)((x * 7u + y * 3u) & 255u);
  case 1:
    return (uint8_t)((x * 5u) & 255u);
  case 2:
    return (uint8_t)((y * 11u) & 255u);
  default:
    return (uint8_t)(255u - (x + y) % 64u);
  }
}

/* One completion: these consumers settle on the calling thread before they return. */
typedef struct Completion {
  int calls;
  void *value;
  char *error;
} Completion;

static void complete(void *ctx, void *value, char *error) {
  Completion *completion = ctx;
  completion->calls += 1;
  completion->value = value;
  completion->error = error;
}

static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL) {
    return NULL;
  }
  uint8_t *bytes = NULL;
  size_t used = 0;
  size_t capacity = 0;
  for (;;) {
    if (used == capacity) {
      capacity = capacity == 0 ? 4096u : capacity * 2u;
      uint8_t *grown = realloc(bytes, capacity);
      if (grown == NULL) {
        free(bytes);
        fclose(file);
        return NULL;
      }
      bytes = grown;
    }
    size_t read = fread(bytes + used, 1, capacity - used, file);
    used += read;
    if (read == 0) {
      break;
    }
  }
  fclose(file);
  *length = used;
  return bytes;
}

/* Decodes bytes through the lent decode group and returns the owned image, or NULL. */
static void *decode(const void *image_decode, uint8_t *bytes, size_t length, const char *mime) {
  Completion completion = {0, NULL, NULL};
  flight_decode_image((void *)image_decode, bytes, length, mime, complete, &completion);
  if (completion.calls != 1 || completion.error != NULL) {
    flight_free_string(completion.error);
    return NULL;
  }
  return completion.value;
}

/* Copies the decoded pixels out and checks their size; returns NULL on any mismatch. */
static uint8_t *copy_pixels(void *image) {
  if (flight_get_decoded_image_width(image) != WIDTH ||
      flight_get_decoded_image_height(image) != HEIGHT) {
    return NULL;
  }
  size_t length = 0;
  if (!flight_get_decoded_image_data(image, NULL, 0, &length) || length != PIXEL_BYTES) {
    return NULL;
  }
  uint8_t *pixels = malloc(PIXEL_BYTES);
  size_t copied = 0;
  if (pixels == NULL || !flight_get_decoded_image_data(image, pixels, PIXEL_BYTES, &copied) ||
      copied != PIXEL_BYTES) {
    free(pixels);
    return NULL;
  }
  return pixels;
}

static bool matches_pattern(const uint8_t *pixels) {
  for (size_t index = 0; index < PIXEL_BYTES; index++) {
    if (pixels[index] != pattern_byte(index)) {
      return false;
    }
  }
  return true;
}

static int check_options(void) {
  void *options = flight_create_image_codecs_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_image_codecs_host_options_max_width(options) == 16384u);
  CHECK(flight_get_image_codecs_host_options_max_height(options) == 16384u);
  CHECK(flight_get_image_codecs_host_options_max_pixels(options) == 64u * 1024u * 1024u);
  CHECK(flight_get_image_codecs_host_options_max_encoded_bytes(options) == 64u * 1024u * 1024u);
  CHECK(flight_set_image_codecs_host_options_max_width(options, 16u) == 16u);
  CHECK(flight_set_image_codecs_host_options_max_height(options, 16u) == 16u);
  CHECK(flight_set_image_codecs_host_options_max_pixels(options, 256u) == 256u);
  CHECK(flight_set_image_codecs_host_options_max_encoded_bytes(options, 1u << 20) == 1u << 20);
  CHECK(flight_get_image_codecs_host_options_max_width(NULL) == 0);
  CHECK(flight_set_image_codecs_host_options_max_width(NULL, 9) == 0);
  FlightImageCodecsHost *host = flight_create_image_codecs_host(options);
  flight_free_image_codecs_host_options(options);
  flight_free_image_codecs_host_options(NULL);
  CHECK(host != NULL);
  CHECK(!flight_is_image_codecs_host_destroyed(host));
  flight_destroy_image_codecs_host(host);
  CHECK(flight_is_image_codecs_host_destroyed(host));
  return 0;
}

static int check_codecs(const char *png_path, const char *jpeg_path, const char *jpeg_pixels_path) {
  size_t png_length = 0;
  size_t jpeg_length = 0;
  size_t expected_length = 0;
  uint8_t *png = read_file(png_path, &png_length);
  uint8_t *jpeg = read_file(jpeg_path, &jpeg_length);
  uint8_t *expected_jpeg = read_file(jpeg_pixels_path, &expected_length);
  CHECK(png != NULL && jpeg != NULL && expected_jpeg != NULL);
  CHECK(expected_length == PIXEL_BYTES);

  FlightImageCodecsHost *host = flight_create_image_codecs_host(NULL);
  CHECK(host != NULL);
  const void *image_decode = flight_get_image_codecs_host_decode_capabilities(host);
  const void *image_encode = flight_get_image_codecs_host_encode_capabilities(host);
  CHECK(image_decode != NULL && image_encode != NULL);
  CHECK(flight_get_image_codecs_host_decode_capabilities(host) == image_decode);
  CHECK(flight_get_image_codecs_host_encode_capabilities(host) == image_encode);

  /* PNG is lossless: the decoded pixels are the generated pattern, alpha included. */
  void *png_image = decode(image_decode, png, png_length, "image/png");
  CHECK(png_image != NULL);
  uint8_t *png_pixels = copy_pixels(png_image);
  CHECK(png_pixels != NULL);
  CHECK(matches_pattern(png_pixels));
  free(png_pixels);

  /* JPEG is lossy: the decoded pixels match the Rust API's decode of the same file exactly. */
  void *jpeg_image = decode(image_decode, jpeg, jpeg_length, "image/jpeg");
  CHECK(jpeg_image != NULL);
  uint8_t *jpeg_pixels = copy_pixels(jpeg_image);
  CHECK(jpeg_pixels != NULL);
  CHECK(memcmp(jpeg_pixels, expected_jpeg, PIXEL_BYTES) == 0);
  free(jpeg_pixels);
  flight_free_decoded_image(jpeg_image);

  /* Encode the decoded PNG back to PNG through the lent encode group and decode it again. */
  Completion encoded = {0, NULL, NULL};
  flight_encode_image((void *)image_encode, png_image, "image/png", NULL, complete, &encoded);
  CHECK(encoded.calls == 1 && encoded.error == NULL && encoded.value != NULL);
  size_t encoded_length = flight_encode_image_result_len(encoded.value);
  CHECK(encoded_length > 8);
  const uint8_t *encoded_bytes = flight_encode_image_result_get(encoded.value, 0);
  CHECK(encoded_bytes != NULL && encoded_bytes[1] == 'P' && encoded_bytes[2] == 'N');
  uint8_t *round_trip_bytes = malloc(encoded_length);
  CHECK(round_trip_bytes != NULL);
  memcpy(round_trip_bytes, encoded_bytes, encoded_length);
  flight_encode_image_result_free(encoded.value);
  void *round_trip = decode(image_decode, round_trip_bytes, encoded_length, "image/png");
  free(round_trip_bytes);
  CHECK(round_trip != NULL);
  uint8_t *round_trip_pixels = copy_pixels(round_trip);
  CHECK(round_trip_pixels != NULL);
  CHECK(matches_pattern(round_trip_pixels));
  free(round_trip_pixels);
  flight_free_decoded_image(round_trip);

  /* The explanations name why a decode or encode would fail, and Ready when it succeeds. */
  void *ready = flight_explain_image_codecs_host_decode(host, png, png_length, "image/png", NULL);
  CHECK(flight_get_image_codecs_host_operation_explanation_reason(ready) == 0);
  flight_free_image_codecs_host_operation_explanation(ready);
  void *malformed = flight_explain_image_codecs_host_decode(host, png, 8, "image/png", NULL);
  CHECK(flight_get_image_codecs_host_operation_explanation_reason(malformed) == 4);
  char *message = flight_get_image_codecs_host_operation_explanation_message(malformed);
  CHECK(message != NULL && message[0] != '\0');
  flight_free_string(message);
  flight_free_image_codecs_host_operation_explanation(malformed);
  void *unsupported = flight_explain_image_codecs_host_decode(host, png, png_length, "image/gif", NULL);
  CHECK(flight_get_image_codecs_host_operation_explanation_reason(unsupported) == 2);
  flight_free_image_codecs_host_operation_explanation(unsupported);
  void *encode_ready = flight_explain_image_codecs_host_encode(host, png_image, "image/jpeg", NULL);
  CHECK(flight_get_image_codecs_host_operation_explanation_reason(encode_ready) == 0);
  flight_free_image_codecs_host_operation_explanation(encode_ready);
  CHECK(flight_explain_image_codecs_host_encode(host, NULL, "image/png", NULL) == NULL);
  CHECK(flight_get_image_codecs_host_operation_explanation_reason(NULL) == 4294967295u);
  CHECK(flight_get_image_codecs_host_operation_explanation_message(NULL) == NULL);
  flight_free_image_codecs_host_operation_explanation(NULL);

  /* A destroyed host's groups, and a forged handle, are refused: the callback completes once with
   * a refusal and no value. */
  flight_destroy_image_codecs_host(host);
  flight_destroy_image_codecs_host(host);
  CHECK(flight_is_image_codecs_host_destroyed(host));
  CHECK(flight_get_image_codecs_host_decode_capabilities(host) == NULL);
  CHECK(flight_explain_image_codecs_host_decode(host, png, png_length, "image/png", NULL) == NULL);
  const void *refused_groups[2] = {image_decode, (const void *)(uintptr_t)0x1003du};
  for (size_t index = 0; index < 2; index++) {
    Completion refused = {0, NULL, NULL};
    flight_decode_image((void *)refused_groups[index], png, png_length, "image/png", complete,
                        &refused);
    CHECK(refused.calls == 1 && refused.value == NULL && refused.error != NULL);
    flight_free_string(refused.error);
  }
  Completion refused_encode = {0, NULL, NULL};
  flight_encode_image((void *)image_encode, png_image, "image/png", NULL, complete, &refused_encode);
  CHECK(refused_encode.calls == 1 && refused_encode.value == NULL && refused_encode.error != NULL);
  flight_free_string(refused_encode.error);
  CHECK(flight_get_image_codecs_host_decode_capabilities(NULL) == NULL);
  CHECK(flight_is_image_codecs_host_destroyed(NULL));
  flight_destroy_image_codecs_host(NULL);

  flight_free_decoded_image(png_image);
  free(png);
  free(jpeg);
  free(expected_jpeg);
  return 0;
}

int main(int argc, char **argv) {
  if (argc != 4) {
    fprintf(stderr, "usage: image_codecs_host <png> <jpeg> <jpeg rgba pixels>\n");
    return 2;
  }
  if (check_options() != 0 || check_codecs(argv[1], argv[2], argv[3]) != 0) {
    return 1;
  }
  printf("flight-ffi image codecs host: ok\n");
  return 0;
}
