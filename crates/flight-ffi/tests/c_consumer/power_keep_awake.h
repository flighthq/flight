#ifndef FLIGHT_TEST_POWER_KEEP_AWAKE_H
#define FLIGHT_TEST_POWER_KEEP_AWAKE_H

#include "flight_ffi.h"

struct power_completion {
  unsigned calls;
  bool succeeded;
};

static void complete_keep_awake_acquire(void *opaque, void *value, char *error) {
  struct power_completion *result = opaque;
  result->calls++;
  result->succeeded =
      error == NULL && value != NULL && flight_get_power_keep_awake_acquire_result_reason(value) == 0;
  flight_free_power_keep_awake_acquire_result(value);
  flight_free_string(error);
}

static void complete_keep_awake_release(void *opaque, void *value, char *error) {
  struct power_completion *result = opaque;
  result->calls++;
  result->succeeded =
      error == NULL && value != NULL && flight_get_power_keep_awake_release_result_reason(value) == 0;
  flight_free_power_keep_awake_release_result(value);
  flight_free_string(error);
}

static bool verify_async_display_keep_awake(void *capability) {
  struct power_completion acquired = {0};
  struct power_completion released = {0};
  /* -1 selects the default display-sleep mode. Both native providers settle on this thread. */
  flight_acquire_power_keep_awake(capability, -1, complete_keep_awake_acquire, &acquired);
  if (acquired.calls != 1 || !acquired.succeeded || !flight_is_power_keep_awake_active(capability)) {
    return false;
  }
  flight_release_power_keep_awake(capability, complete_keep_awake_release, &released);
  return released.calls == 1 && released.succeeded && !flight_is_power_keep_awake_active(capability);
}

#endif
