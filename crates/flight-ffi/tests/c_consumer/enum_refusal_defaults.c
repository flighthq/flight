/* Enum returns refused from C. A wrapper whose enum declares its own default refuses a NULL or
 * dead argument with that default, as its header contract states, never with the enum's first
 * variant: an absent platform capability or user agent is Unknown, not Web or Gecko, and a NULL
 * bitmap font reads Raster, its declared default, where it once read Msdf. */

#include <stdbool.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi enum refusal defaults: FAILED %s\n", what);
    failures += 1;
  }
}

int main(void) {
  /* PlatformName Unknown 6, PlatformKind Unknown 3, PlatformEngine Unknown 3, PlatformRuntime
   * Unknown 5, BitmapFontEncoding Raster 1. */
  check(flight_get_platform_name(NULL) == 6, "flight_get_platform_name(NULL) is Unknown");
  check(flight_get_platform_kind(NULL) == 3, "flight_get_platform_kind(NULL) is Unknown");
  check(flight_get_platform_engine(NULL) == 3, "flight_get_platform_engine(NULL) is Unknown");
  check(flight_get_platform_runtime(NULL) == 5, "flight_get_platform_runtime(NULL) is Unknown");
  check(flight_parse_user_agent_name(NULL) == 6, "flight_parse_user_agent_name(NULL) is Unknown");
  check(flight_parse_user_agent_engine(NULL) == 3, "flight_parse_user_agent_engine(NULL) is Unknown");
  check(flight_get_bitmap_font_encoding(NULL) == 1, "flight_get_bitmap_font_encoding(NULL) is Raster");
  /* A real user agent still parses to its own values. */
  const char *firefox = "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0";
  check(flight_parse_user_agent_name(firefox) == 3, "a Linux Firefox user agent names Linux");
  check(flight_parse_user_agent_engine(firefox) == 0, "a Firefox user agent names Gecko");
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi enum refusal defaults: ok\n");
  return 0;
}
