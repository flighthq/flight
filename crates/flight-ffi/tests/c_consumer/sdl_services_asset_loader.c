/* Strict C end-to-end asset loading on the SDL service host. The host lends its spawn and timer
 * capabilities; a loader context, an asset library, a grouped descriptor and a C byte loader are
 * built from them. A group load reaches the C load callback through the library's loader, the
 * descriptor reports Loading while the callback's completion is unsettled, and once the completion
 * is settled the host's pump drives the spawned acquisition to Resident. Replacing the loader and
 * dropping the library each release one loader context exactly once, and after the host is
 * destroyed its lent capabilities are refused. */

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

/* AssetLoadStatus discriminants, in declaration order. */
enum { FREED, LOADING, MISSING_DESCRIPTOR, MISSING_LOADER, NEVER_ACQUIRED, RESIDENT };

struct loader_state {
  unsigned loads;
  unsigned releases;
  void *pending;
};

static void load_bytes(void *context, void *descriptor, void *completion) {
  struct loader_state *state = context;
  state->loads++;
  (void)descriptor;
  state->pending = completion;
}

static void release_state(void *context) {
  struct loader_state *state = context;
  state->releases++;
}

static int32_t load_integer(void *context) {
  struct loader_state *state = context;
  state->loads++;
  return 42;
}

static uint32_t status_of(void *library, const char *id) {
  void *explanation = flight_explain_asset_load(library, id);
  uint32_t status = flight_get_asset_load_explanation_status(explanation);
  flight_free_asset_load_explanation(explanation);
  return status;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "strict-c-assets");
  CHECK(host != NULL);
  void *spawn = flight_get_sdl_service_host_spawn(host);
  void *timer = (void *)flight_get_sdl_service_host_timer(host);
  CHECK(spawn != NULL && timer != NULL);
  CHECK(flight_get_sdl_service_host_spawn(host) == spawn);

  void *context = flight_create_resource_loader_context(spawn, timer);
  CHECK(context != NULL);
  void *library = flight_create_asset_library(context);
  CHECK(library != NULL);
  void *loader = flight_create_resource_loader(NULL, context);
  CHECK(loader != NULL);
  flight_free_resource_loader_context(context);

  CHECK(status_of(library, "hero") == MISSING_DESCRIPTOR);
  const char *groups[] = {"level"};
  void *descriptor = flight_create_grouped_asset_descriptor("hero", "hero.bin", "bytes", groups, 1);
  flight_register_asset_descriptor(library, descriptor);
  flight_free_asset_descriptor_ref(descriptor);
  CHECK(status_of(library, "hero") == MISSING_LOADER);

  /* A replaced loader releases its context once; the replacement serves the loads. */
  struct loader_state replaced = {0};
  struct loader_state state = {0};
  CHECK(!flight_register_asset_byte_loader(library, "bytes", NULL, &replaced, release_state));
  CHECK(replaced.releases == 0);
  CHECK(flight_register_asset_byte_loader(library, "bytes", load_bytes, &replaced, release_state));
  CHECK(flight_register_asset_byte_loader(library, "bytes", load_bytes, &state, release_state));
  CHECK(replaced.releases == 1 && replaced.loads == 0);
  CHECK(status_of(library, "hero") == NEVER_ACQUIRED);

  void *group = flight_load_asset_group(library, "level", NULL);
  CHECK(group != NULL);
  for (int pumps = 0; state.loads == 0 && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
  }
  CHECK(state.loads == 1 && state.pending != NULL);
  CHECK(status_of(library, "hero") == LOADING);
  CHECK(flight_pump_sdl_service_host(host));
  CHECK(status_of(library, "hero") == LOADING);
  CHECK(flight_get_asset_byte_length(library, "hero") == -1);

  uint8_t payload[] = {0x46, 0x4c, 0x49, 0x54};
  CHECK(!flight_complete_asset_byte_load(NULL, payload, sizeof payload));
  CHECK(!flight_complete_asset_byte_load(state.pending, NULL, 4));
  CHECK(flight_complete_asset_byte_load(state.pending, payload, sizeof payload));
  state.pending = NULL;
  for (int pumps = 0; status_of(library, "hero") != RESIDENT && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
  }
  CHECK(status_of(library, "hero") == RESIDENT);
  CHECK(flight_get_asset_byte_length(library, "hero") == (int64_t)sizeof payload);
  void *resident = flight_get_asset_bytes(library, "hero");
  CHECK(resident != NULL && flight_vec_u8_len(resident) == sizeof payload);
  const uint8_t *first = flight_vec_u8_get(resident, 0);
  CHECK(first != NULL && *first == payload[0]);
  flight_vec_u8_free(resident);
  CHECK(state.loads == 1);

  FlightAssetByteAcquisition *cached = flight_acquire_asset_bytes(library, "hero");
  CHECK(cached != NULL && flight_poll_asset_byte_acquisition(cached, NULL) == 1);
  CHECK(flight_poll_asset_byte_acquisition(cached, &resident) == 1);
  CHECK(resident != NULL);
  const uint8_t *second = flight_vec_u8_get(resident, 1);
  CHECK(second != NULL && *second == payload[1]);
  flight_vec_u8_free(resident);
  flight_free_asset_byte_acquisition(cached);
  flight_release_asset(library, "hero");
  CHECK(state.loads == 1 && status_of(library, "hero") == RESIDENT);

  descriptor = flight_create_asset_descriptor("level-map", "level.bin", "bytes");
  flight_register_asset_descriptor(library, descriptor);
  flight_free_asset_descriptor_ref(descriptor);
  FlightAssetByteAcquisition *single = flight_acquire_asset_bytes(library, "level-map");
  CHECK(single != NULL && state.loads == 2 && state.pending != NULL);
  CHECK(flight_poll_asset_byte_acquisition(single, &resident) == 0 && resident == NULL);
  CHECK(flight_get_asset_bytes(library, "level-map") == NULL);
  CHECK(flight_complete_asset_byte_load(state.pending, NULL, 0));
  state.pending = NULL;
  for (int pumps = 0; status_of(library, "level-map") != RESIDENT && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
  }
  CHECK(flight_poll_asset_byte_acquisition(single, &resident) == 1);
  CHECK(resident != NULL && flight_vec_u8_len(resident) == 0);
  flight_vec_u8_free(resident);
  flight_free_asset_byte_acquisition(single);
  flight_release_asset(library, "level-map");
  CHECK(status_of(library, "level-map") == FREED);

  FlightAssetByteAcquisition *missing = flight_acquire_asset_bytes(library, "missing");
  CHECK(missing != NULL && flight_poll_asset_byte_acquisition(missing, &resident) == -1);
  CHECK(resident == NULL && state.loads == 2);
  flight_free_asset_byte_acquisition(missing);

  /* A load the C loader fails polls as a load failure and leaves no resident bytes. */
  descriptor = flight_create_asset_descriptor("broken", "broken.bin", "bytes");
  flight_register_asset_descriptor(library, descriptor);
  flight_free_asset_descriptor_ref(descriptor);
  FlightAssetByteAcquisition *broken = flight_acquire_asset_bytes(library, "broken");
  CHECK(broken != NULL && state.loads == 3 && state.pending != NULL);
  CHECK(!flight_fail_asset_byte_load(NULL, "strict-c failure"));
  CHECK(flight_fail_asset_byte_load(state.pending, "strict-c failure"));
  state.pending = NULL;
  int32_t polled = 0;
  for (int pumps = 0; polled == 0 && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
    polled = flight_poll_asset_byte_acquisition(broken, &resident);
  }
  CHECK(polled == -1 && resident == NULL);
  CHECK(flight_get_asset_bytes(library, "broken") == NULL);
  flight_free_asset_byte_acquisition(broken);

  /* Retrieval, acquisition and registration refuse missing ids and NULL arguments; a refused
   * registration never calls its release function, which the release counts below confirm. */
  CHECK(flight_get_asset_bytes(library, "missing") == NULL);
  CHECK(flight_get_asset_bytes(library, NULL) == NULL);
  CHECK(flight_get_asset_bytes(NULL, "hero") == NULL);
  CHECK(flight_acquire_asset_bytes(library, NULL) == NULL);
  CHECK(flight_acquire_asset_bytes(NULL, "hero") == NULL);
  CHECK(!flight_register_asset_byte_loader(NULL, "bytes", load_bytes, &state, release_state));
  CHECK(!flight_register_asset_byte_loader(library, NULL, load_bytes, &state, release_state));
  CHECK(!flight_register_asset_byte_loader(library, "\xff", load_bytes, &state, release_state));
  CHECK(state.releases == 0 && state.loads == 3);

  flight_free_unit_resource_load_result_shared_future(group);
  flight_dispose_asset_library(library);
  flight_free_asset_library_ref(library);
  for (int pumps = 0; state.releases == 0 && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
  }
  CHECK(state.releases == 1 && replaced.releases == 1);

  struct loader_state integer = {0};
  CHECK(flight_queue_i32_resource_load(loader, NULL, &integer, release_state) == NULL);
  CHECK(integer.releases == 0);
  FlightI32ResourceLoad *job = flight_queue_i32_resource_load(
      loader, load_integer, &integer, release_state);
  CHECK(job != NULL && integer.loads == 0);
  int32_t answer = -1;
  CHECK(flight_poll_i32_resource_load(job, &answer) == 0 && answer == -1);
  flight_start_resource_load(loader);
  int32_t outcome = 0;
  for (int pumps = 0; outcome == 0 && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
    outcome = flight_poll_i32_resource_load(job, &answer);
  }
  CHECK(outcome == 1 && answer == 42 && integer.loads == 1);
  CHECK(flight_poll_i32_resource_load(job, NULL) == 1);
  flight_free_i32_resource_load(job);
  flight_dispose_resource_loader(loader);
  flight_free_resource_loader_ref(loader);
  for (int pumps = 0; integer.releases == 0 && pumps < 64; pumps++) {
    CHECK(flight_pump_sdl_service_host(host));
  }
  CHECK(integer.releases == 1);

  CHECK(flight_destroy_sdl_service_host(host));
  CHECK(!flight_pump_sdl_service_host(host));
  CHECK(flight_get_sdl_service_host_spawn(host) == NULL);
  CHECK(flight_create_resource_loader_context(spawn, timer) == NULL);
  return 0;
}
