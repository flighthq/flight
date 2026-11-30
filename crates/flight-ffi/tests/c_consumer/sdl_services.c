#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

#define CHECK(condition)                                             \
  do {                                                               \
    if (!(condition)) {                                              \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__,     \
              #condition);                                           \
      return 1;                                                      \
    }                                                                \
  } while (0)

struct bool_result {
  unsigned calls;
  bool value;
  char *error;
};

struct text_result {
  unsigned calls;
  char *value;
  char *error;
};

static void complete_bool(void *context, bool value, char *error) {
  struct bool_result *result = context;
  result->calls++;
  result->value = value;
  result->error = error;
}

static void complete_text(void *context, char *value, char *error) {
  struct text_result *result = context;
  result->calls++;
  result->value = value;
  result->error = error;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "strict-c");
  CHECK(host != NULL);
  const void *clipboard = flight_get_sdl_service_host_clipboard_text(host);
  CHECK(clipboard != NULL);
  CHECK(flight_get_sdl_service_host_clipboard_text(host) == clipboard);
  CHECK(flight_get_sdl_service_host_audio_device(host) != NULL);
  CHECK(flight_get_sdl_service_host_audio_mixer(host) != NULL);

  struct bool_result written = {0};
  flight_write_clipboard_text(clipboard, "Flight SDL service", complete_bool, &written);
  CHECK(written.calls == 0);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(written.calls == 1 && written.value && written.error == NULL);

  struct text_result read = {0};
  flight_read_clipboard_text(clipboard, complete_text, &read);
  CHECK(read.calls == 0);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(read.calls == 1 && read.error == NULL && read.value != NULL);
  CHECK(strcmp(read.value, "Flight SDL service") == 0);
  flight_free_string(read.value);

  struct text_result pending = {0};
  flight_read_clipboard_text(clipboard, complete_text, &pending);
  CHECK(pending.calls == 0);
  CHECK(flight_destroy_sdl_service_host(host));
  CHECK(pending.calls == 1 && pending.value == NULL && pending.error != NULL);
  flight_free_string(pending.error);
  CHECK(!flight_pump_sdl_service_host(host));
  CHECK(!flight_destroy_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_clipboard_text(host) == NULL);

  struct text_result stale = {0};
  flight_read_clipboard_text(clipboard, complete_text, &stale);
  CHECK(stale.calls == 1 && stale.value == NULL && stale.error != NULL);
  flight_free_string(stale.error);
  return 0;
}
