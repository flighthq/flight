#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                        \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

/* Read through EOF so an unexpected frame also makes the test fail. */
static bool compare_stream(int fd, const char *expected) {
  char frame[256];
  size_t used = 0;
  while (used < sizeof frame) {
    ssize_t count = read(fd, frame + used, sizeof frame - used);
    if (count < 0) {
      return false;
    }
    if (count == 0) {
      return used == strlen(expected) && memcmp(frame, expected, used) == 0;
    }
    used += (size_t)count;
  }
  return false;
}

int main(void) {
  int first[2];
  int second[2];
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, first) == 0);
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, second) == 0);
  pid_t child = fork();
  CHECK(child >= 0);
  alarm(15);
  if (child == 0) {
    close(first[0]);
    close(second[0]);
    const bool first_ok =
        compare_stream(first[1], "[\"first\\nline\",[1,null,\"hello\",{\"ok\":true}]]\n");
    const bool second_ok = compare_stream(
        second[1], "[\"second\",[]]\n[\"bound\",[1,null,\"hello\",{\"ok\":true}]]\n[\"empty\",[]]\n");
    close(first[1]);
    close(second[1]);
    _exit(first_ok && second_ok ? 0 : 1);
  }
  CHECK(close(first[1]) == 0);
  CHECK(close(second[1]) == 0);

  FlightUnixIpcHost *host = flight_create_unix_ipc_host();
  FlightUnixIpcHost *foreign_host = flight_create_unix_ipc_host();
  CHECK(host != NULL && foreign_host != NULL);
  CHECK(flight_duplicate_unix_ipc_target(NULL, first[0]) == NULL);
  CHECK(flight_duplicate_unix_ipc_target(host, -1) == NULL);
  int unconnected = socket(AF_UNIX, SOCK_STREAM, 0);
  CHECK(unconnected >= 0);
  CHECK(flight_duplicate_unix_ipc_target(host, unconnected) == NULL);
  CHECK(close(unconnected) == 0);
  FlightUnixIpcTarget *first_target = flight_duplicate_unix_ipc_target(host, first[0]);
  FlightUnixIpcTarget *second_target = flight_duplicate_unix_ipc_target(host, second[0]);
  CHECK(first_target != NULL && second_target != NULL && first_target != second_target);
  CHECK(close(first[0]) == 0);

  void *args = flight_create_json_value("[1,null,\"hello\",{\"ok\":true}]");
  void *invalid = flight_create_json_value("{\"not\":\"an argument array\"}");
  CHECK(args != NULL && invalid != NULL);
  CHECK(!flight_send_unix_ipc_message_to(foreign_host, first_target, "foreign", args));
  CHECK(!flight_send_unix_ipc_message_to(host, second_target, "invalid", invalid));
  CHECK(flight_send_unix_ipc_message_to(host, first_target, "first\nline", args));
  CHECK(flight_send_unix_ipc_message_to(host, second_target, "second", NULL));
  flight_send_unix_ipc_message(NULL, "invalid endpoint", args);
  flight_send_unix_ipc_message(second_target, "invalid arguments", invalid);
  flight_send_unix_ipc_message(second_target, "bound", args);
  flight_send_unix_ipc_message(second_target, "empty", NULL);
  CHECK(flight_close_unix_ipc_target(first_target));
  CHECK(!flight_close_unix_ipc_target(first_target));
  CHECK(!flight_send_unix_ipc_message_to(host, first_target, "closed", args));
  flight_send_unix_ipc_message(first_target, "closed", args);
  flight_free_unix_ipc_target(first_target);
  CHECK(!flight_send_unix_ipc_message_to(host, first_target, "stale", args));
  flight_send_unix_ipc_message(first_target, "stale", args);

  /* Refusing a disconnected peer is safe even when C owns the calling process and its signals. */
  int disconnected[2];
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, disconnected) == 0);
  FlightUnixIpcTarget *disconnected_target = flight_duplicate_unix_ipc_target(host, disconnected[0]);
  CHECK(disconnected_target != NULL);
  CHECK(close(disconnected[0]) == 0 && close(disconnected[1]) == 0);
  CHECK(!flight_send_unix_ipc_message_to(host, disconnected_target, "disconnected", NULL));
  CHECK(!flight_close_unix_ipc_target(disconnected_target));
  flight_free_unix_ipc_target(disconnected_target);

  CHECK(flight_destroy_unix_ipc_host(host));
  CHECK(!flight_destroy_unix_ipc_host(host));
  CHECK(!flight_send_unix_ipc_message_to(host, second_target, "destroyed", args));
  flight_send_unix_ipc_message(second_target, "destroyed", args);
  CHECK(!flight_close_unix_ipc_target(second_target));
  CHECK(fcntl(second[0], F_GETFD) >= 0);
  CHECK(close(second[0]) == 0);
  flight_free_unix_ipc_target(second_target);
  flight_free_unix_ipc_host(foreign_host);
  CHECK(!flight_destroy_unix_ipc_host(foreign_host));
  flight_free_unix_ipc_host(NULL);
  flight_free_json_value(invalid);
  flight_free_json_value(args);

  int status = 0;
  CHECK(waitpid(child, &status, 0) == child);
  CHECK(WIFEXITED(status) && WEXITSTATUS(status) == 0);
  alarm(0);
  puts("flight-ffi Unix IPC host: ok");
  return 0;
}
