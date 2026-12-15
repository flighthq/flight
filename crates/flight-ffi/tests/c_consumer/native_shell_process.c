/* The std-only native shell process host from strict C: argument vectors, cwd/environment,
 * three piped streams, nonzero exit, termination, missing executables, and retired tokens. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi native shell process: FAILED %s\n", what);
    failures += 1;
  }
}

static bool write_all(FlightNativeShellProcess *process, const char *text) {
  size_t offset = 0;
  size_t length = strlen(text);
  while (offset < length) {
    size_t count = flight_write_native_shell_process_stdin(
        process, (void *)((const uint8_t *)text + offset), length - offset);
    if (count == 0) {
      return false;
    }
    offset += count;
  }
  return true;
}

static void read_all(FlightNativeShellProcess *process, bool stderr_stream, char *out,
                     size_t capacity) {
  size_t length = 0;
  while (length + 1 < capacity) {
    size_t count = stderr_stream
                       ? flight_read_native_shell_process_stderr(
                             process, (uint8_t *)out + length, capacity - length - 1)
                       : flight_read_native_shell_process_stdout(
                             process, (uint8_t *)out + length, capacity - length - 1);
    if (count == 0) {
      break;
    }
    length += count;
  }
  out[length] = '\0';
}

static FlightNativeShellProcess *spawn_sh(const FlightNativeShellProcessCapability *capability,
                                          const char *script) {
  const char *args[] = {"-c", script};
  return flight_spawn_native_shell_process(capability, "/bin/sh", args, 2, NULL, NULL, NULL, 0, NULL);
}

int main(void) {
  FlightNativeShellHost *host = flight_create_native_shell_host();
  check(host != NULL, "the host is created");
  const FlightNativeShellProcessCapability *capability =
      flight_get_native_shell_host_process_capability(host);
  check(capability != NULL, "the host lends its process capability");
  check(flight_get_native_shell_host_process_capability(host) == capability,
        "the process capability token is stable");

  const char *echo_args[] = {
      "-c",
      "read line; printf 'stdout:%s:%s:%s' \"$line\" \"$FLIGHT_SHELL_TEST\" \"$PWD\"; "
      "printf 'stderr:%s' \"$line\" >&2",
  };
  const char *environment_keys[] = {"FLIGHT_SHELL_TEST"};
  const char *environment_values[] = {"env-ok"};
  char *reason = (char *)"must be cleared";
  FlightNativeShellProcess *echo = flight_spawn_native_shell_process(
      capability, "/bin/sh", echo_args, 2, "/tmp", environment_keys, environment_values, 1, &reason);
  check(reason == NULL, "success clears the failure output");
  check(echo != NULL, "echo process spawns");
  check(write_all(echo, "hello process\n"), "stdin accepts bytes");
  check(flight_close_native_shell_process_stdin(echo), "stdin closes");
  char stdout_text[256];
  char stderr_text[256];
  read_all(echo, false, stdout_text, sizeof stdout_text);
  read_all(echo, true, stderr_text, sizeof stderr_text);
  int32_t code = -1;
  bool has_code = false;
  char *signal = NULL;
  check(flight_wait_native_shell_process_exit(echo, &code, &has_code, &signal),
        "echo exit settles");
  check(has_code && code == 0 && signal == NULL, "echo exits successfully");
  check(strcmp(stdout_text, "stdout:hello process:env-ok:/tmp") == 0,
        "stdout, environment, and cwd round-trip");
  check(strcmp(stderr_text, "stderr:hello process") == 0, "stderr round-trips");
  flight_free_string(signal);

  FlightNativeShellProcess *nonzero = spawn_sh(capability, "exit 23");
  code = -1;
  has_code = false;
  signal = NULL;
  check(nonzero != NULL &&
            flight_wait_native_shell_process_exit(nonzero, &code, &has_code, &signal),
        "nonzero exit settles");
  check(has_code && code == 23 && signal == NULL, "nonzero code is exact");
  flight_free_string(signal);

  const char *sleep_args[] = {"60"};
  FlightNativeShellProcess *sleeping = flight_spawn_native_shell_process(
      capability, "/bin/sleep", sleep_args, 1, NULL, NULL, NULL, 0, NULL);
  check(sleeping != NULL && flight_terminate_native_shell_process(sleeping),
        "terminate reaches a live child");
  check(flight_terminate_native_shell_process(sleeping), "terminate is idempotent");
  code = -1;
  has_code = false;
  signal = NULL;
  check(flight_wait_native_shell_process_exit(sleeping, &code, &has_code, &signal),
        "terminated exit settles");
  check(has_code || signal != NULL, "termination reports a terminal status");
  flight_free_string(signal);

  FlightNativeShellProcess *missing = flight_spawn_native_shell_process(
      capability, "/tmp/flight-host-shell-definitely-missing", NULL, 0, NULL, NULL, NULL, 0, &reason);
  check(missing == NULL, "no child was started");
  check(reason && strstr(reason, "definitely-missing") && strstr(reason, "os error"),
        "spawn reports the launch failure immediately");
  flight_free_string(reason);

  flight_destroy_native_shell_host(host);
  check(flight_get_native_shell_host_process_capability(host) == NULL,
        "destroy retires the process capability");
  check(flight_spawn_native_shell_process(capability, "/bin/sh", NULL, 0, NULL, NULL, NULL, 0, NULL) ==
            NULL,
        "a retired capability cannot spawn");

  flight_free_native_shell_process(echo);
  flight_free_native_shell_process(nonzero);
  flight_free_native_shell_process(sleeping);
  flight_free_native_shell_process(missing);
  flight_free_native_shell_process(NULL);
  check(!flight_terminate_native_shell_process(echo), "a freed process token refuses");
  flight_destroy_native_shell_host(host);
  flight_destroy_native_shell_host(NULL);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi native shell process: ok\n");
  return 0;
}
