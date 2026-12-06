/* The native platform host from C. Its lent capability feeds the SDK's own platform readers, which
 * report the compile-time target and, on Linux, the running kernel; the platform it names drives
 * accelerator resolution. A destroyed, NULL or forged host or capability reads as Unknown. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

/* PlatformName, PlatformKind, PlatformRuntime, PlatformEngine, PlatformEndianness and
 * ShortcutModifier discriminants, in declaration order. */
enum { LINUX = 3, NAME_UNKNOWN = 6 };
enum { DESKTOP = 0, KIND_UNKNOWN = 3 };
enum { NATIVE = 4, RUNTIME_UNKNOWN = 5 };
enum { ENGINE_UNKNOWN = 3 };
enum { LITTLE = 1 };
enum { CONTROL = 2 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi native platform host: FAILED %s\n", what);
    failures += 1;
  }
}

static bool owned_text_is(char *text, const char *expected) {
  bool ok = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return ok;
}

int main(void) {
  FlightNativePlatformHost *host = flight_create_native_platform_host();
  check(host != NULL, "the host is created");
  void *platform = (void *)flight_get_native_platform_host_capability(host);
  check(platform != NULL, "the host lends its platform capability");
  check(flight_get_native_platform_host_capability(host) == platform,
        "the lent capability is stable");

  uint32_t name = flight_get_platform_name(platform);
  check(flight_get_platform_runtime(platform) == NATIVE, "the runtime is native");
  check(flight_get_platform_engine(platform) == ENGINE_UNKNOWN, "a native host has no browser engine");
  check(flight_is_platform_native(platform) && !flight_is_platform_web(platform),
        "the platform is native, not web");

  void *info = flight_create_platform_info();
  flight_get_platform_info(info, platform);
  check(flight_get_platform_info_name(info) == name, "the snapshot names the same platform");
  check(flight_get_platform_info_pointer_width(info) == (int32_t)(sizeof(void *) * 8),
        "the pointer width is the target's");
  uint16_t probe = 1;
  bool little = *(const uint8_t *)&probe == 1;
  check((flight_get_platform_info_endianness(info) == LITTLE) == little,
        "the byte order is the target's");
#if defined(__x86_64__)
  check(owned_text_is(flight_get_platform_info_arch(info), "x64"), "x86_64 reads as x64");
#elif defined(__aarch64__)
  check(owned_text_is(flight_get_platform_info_arch(info), "arm64"), "aarch64 reads as arm64");
#endif

#if defined(__linux__)
  check(name == LINUX, "Linux names Linux");
  check(flight_get_platform_kind(platform) == DESKTOP && flight_is_platform_desktop(platform) &&
            !flight_is_platform_mobile(platform) && !flight_is_platform_touch(platform),
        "Linux is a desktop without touch");
  char release[256] = {0};
  FILE *file = fopen("/proc/sys/kernel/osrelease", "r");
  check(file != NULL && fgets(release, sizeof release, file) != NULL, "the kernel release reads");
  if (file != NULL) {
    fclose(file);
  }
  release[strcspn(release, "\n")] = '\0';
  check(owned_text_is(flight_get_platform_info_version(info), release),
        "the version is the running kernel release");
  check(flight_is_platform_version_at_least(platform, "2.6"), "the kernel is at least 2.6");
  check(flight_resolve_command_or_control_modifier(name) == CONTROL,
        "CommandOrControl resolves to Control on Linux");
  check(owned_text_is(flight_format_accelerator_for_display("Shift+CommandOrControl+Option+K", name),
                      "Alt+Shift+Ctrl+K"),
        "an accelerator displays for Linux");
#endif
  flight_free_platform_info(info);

  flight_destroy_native_platform_host(host);
  check(flight_get_native_platform_host_capability(host) == NULL,
        "a destroyed host lends nothing");
  check(flight_get_platform_name(platform) == NAME_UNKNOWN &&
            flight_get_platform_kind(platform) == KIND_UNKNOWN &&
            flight_get_platform_runtime(platform) == RUNTIME_UNKNOWN && !flight_is_platform_native(platform),
        "a retired capability reads as Unknown");
  flight_destroy_native_platform_host(host);
  flight_destroy_native_platform_host(NULL);
  check(flight_get_native_platform_host_capability(NULL) == NULL, "a NULL host lends nothing");
  check(flight_get_platform_name((void *)(uintptr_t)0x1001) == NAME_UNKNOWN,
        "a forged capability reads as Unknown");

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi native platform host: ok\n");
  return 0;
}
