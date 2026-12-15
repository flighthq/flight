/* Strict C display keep-awake through the SDL service host's lent capability token and the stock
 * power functions. Two service hosts may coexist, so each keeps its own hold: releasing or
 * destroying one leaves the other holding. SDL's dummy video driver has no screen-saver facility,
 * so a real switch change is refused; the test checks that a refused acquire takes no hold and
 * leaves SDL's switch as it found it. Every call on a NULL, wrong-kind or stale token fails closed. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"
#include "power_keep_awake.h"

#define CHECK(condition)                                             \
  do {                                                               \
    if (!(condition)) {                                              \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__,     \
              #condition);                                           \
      return 1;                                                      \
    }                                                                \
  } while (0)

/* Declared here so the test needs no SDL headers. */
extern bool SDL_DisableScreenSaver(void);
extern bool SDL_EnableScreenSaver(void);
extern bool SDL_ScreenSaverEnabled(void);

static bool acquire_display(void *capability) {
  struct power_completion acquired = {0};
  flight_acquire_power_keep_awake(capability, -1, complete_keep_awake_acquire, &acquired);
  return acquired.calls == 1 && acquired.succeeded;
}

static bool release_display(void *capability) {
  struct power_completion released = {0};
  flight_release_power_keep_awake(capability, complete_keep_awake_release, &released);
  return released.calls == 1 && released.succeeded;
}

int main(int argc, char **argv) {
  CHECK(argc == 2);
  CHECK(flight_get_sdl_service_host_power_keep_awake(NULL) == NULL);
  CHECK(!flight_is_power_keep_awake_active(NULL));

  FlightSdlServiceHost *first = flight_create_sdl_service_host(argv[1], "flight-power-first");
  CHECK(first != NULL);
  void *first_keep_awake = flight_get_sdl_service_host_power_keep_awake(first);
  CHECK(first_keep_awake != NULL);
  CHECK(flight_get_sdl_service_host_power_keep_awake(first) == first_keep_awake);
  /* A live token of another kind is refused before anything is read. */
  void *wrong_kind = flight_get_sdl_service_host_spawn(first);
  CHECK(wrong_kind != NULL && wrong_kind != first_keep_awake);
  CHECK(!flight_is_power_keep_awake_active(wrong_kind));
  CHECK(!acquire_display(wrong_kind));
  CHECK(verify_async_display_keep_awake(first_keep_awake));

  bool default_enabled = SDL_ScreenSaverEnabled();
  if (!default_enabled) {
    /* SDL flips its switch before the dummy driver refuses; a refused acquire puts it back. */
    (void)SDL_EnableScreenSaver();
    CHECK(SDL_ScreenSaverEnabled());
    CHECK(!acquire_display(first_keep_awake));
    CHECK(!flight_is_power_keep_awake_active(first_keep_awake));
    CHECK(SDL_ScreenSaverEnabled());
    (void)SDL_DisableScreenSaver();
  }

  FlightSdlServiceHost *second = flight_create_sdl_service_host(argv[1], "flight-power-second");
  CHECK(second != NULL);
  void *second_keep_awake = flight_get_sdl_service_host_power_keep_awake(second);
  CHECK(second_keep_awake != NULL && second_keep_awake != first_keep_awake);
  CHECK(acquire_display(first_keep_awake));
  CHECK(acquire_display(second_keep_awake));
  CHECK(release_display(first_keep_awake));
  CHECK(!flight_is_power_keep_awake_active(first_keep_awake));
  CHECK(flight_is_power_keep_awake_active(second_keep_awake));

  CHECK(acquire_display(first_keep_awake));
  CHECK(flight_destroy_sdl_service_host(second));
  CHECK(flight_get_sdl_service_host_power_keep_awake(second) == NULL);
  /* The token dies with its host; the other owner keeps its hold. */
  CHECK(!flight_is_power_keep_awake_active(second_keep_awake));
  CHECK(!acquire_display(second_keep_awake));
  CHECK(flight_is_power_keep_awake_active(first_keep_awake));

  CHECK(release_display(first_keep_awake));
  CHECK(SDL_ScreenSaverEnabled() == default_enabled);
  CHECK(flight_destroy_sdl_service_host(first));
  CHECK(!flight_is_power_keep_awake_active(first_keep_awake));
  puts("flight-ffi sdl service keep-awake: ok");
  return 0;
}
