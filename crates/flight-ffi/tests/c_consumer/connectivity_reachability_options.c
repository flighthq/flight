/* Strict C use of the SDK's own reachability options constructor. The url is copied; a NaN timeout
 * means absent and any other value is present; every field is then read and rewritten through the
 * generated accessors. NULL or invalid UTF-8 urls return NULL. */

#include <math.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi connectivity reachability options: FAILED %s\n", what);
  }
  return ok;
}

static bool url_is(void *options, const char *expected) {
  char *url = flight_get_connectivity_reachability_options_url(options);
  bool ok = url != NULL && strcmp(url, expected) == 0;
  flight_free_string(url);
  return ok;
}

int main(void) {
  int ok = 1;

  char url[] = "https://example.invalid/ping";
  void *timed = flight_create_connectivity_reachability_options(url, 2.5f);
  url[0] = 'X';
  float timeout = 0.0f;
  ok &= check(timed != NULL && url_is(timed, "https://example.invalid/ping"),
              "the url is copied, not borrowed");
  ok &= check(flight_has_connectivity_reachability_options_timeout(timed) &&
                  flight_get_connectivity_reachability_options_timeout(timed, &timeout) &&
                  timeout == 2.5f,
              "a present timeout");
  ok &= check(flight_clear_connectivity_reachability_options_timeout(timed) &&
                  !flight_has_connectivity_reachability_options_timeout(timed),
              "the timeout clears");
  flight_free_connectivity_reachability_options(timed);

  void *untimed = flight_create_connectivity_reachability_options("https://a.invalid", NAN);
  ok &= check(untimed != NULL && !flight_has_connectivity_reachability_options_timeout(untimed),
              "NaN means absent");
  ok &= check(flight_set_connectivity_reachability_options_timeout(untimed, 1.0f) &&
                  flight_get_connectivity_reachability_options_timeout(untimed, &timeout) &&
                  timeout == 1.0f,
              "the timeout is set after construction");
  ok &= check(flight_set_connectivity_reachability_options_url(untimed, "https://b.invalid") &&
                  url_is(untimed, "https://b.invalid"),
              "the url is rewritten");
  ok &= check(!flight_set_connectivity_reachability_options_url(untimed, NULL) &&
                  url_is(untimed, "https://b.invalid"),
              "a NULL url changes nothing");
  flight_free_connectivity_reachability_options(untimed);

  ok &= check(flight_create_connectivity_reachability_options(NULL, 1.0f) == NULL &&
                  flight_create_connectivity_reachability_options("\xff", 1.0f) == NULL,
              "NULL and invalid UTF-8 urls are refused");

  if (ok) {
    printf("flight-ffi connectivity reachability options: ok\n");
  }
  return ok ? 0 : 1;
}
