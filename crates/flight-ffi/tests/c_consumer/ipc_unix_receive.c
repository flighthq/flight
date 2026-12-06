#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                           \
  do {                                                                                             \
    if (!(condition)) {                                                                            \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                        \
      return 1;                                                                                    \
    }                                                                                              \
  } while (0)

typedef struct {
  const char *expected[2];
  size_t received;
  size_t releases;
  bool matches;
  FlightUnixIpcMessageSubscription *stop_during_callback;
} Receiver;

/* The generated C ABI carries borrowed JSON as an opaque void pointer. */
static void receive(void *ctx, void *arguments) {
  Receiver *receiver = ctx;
  char *text = flight_get_json_value_text(arguments);
  const char *expected = receiver->received < 2 ? receiver->expected[receiver->received] : NULL;
  receiver->matches = receiver->matches && text && expected && strcmp(text, expected) == 0;
  receiver->received++;
  flight_free_string(text);
  if (receiver->stop_during_callback) {
    flight_free_unix_ipc_message_subscription(receiver->stop_during_callback);
    receiver->matches = receiver->matches && receiver->releases == 0;
    receiver->stop_during_callback = NULL;
  }
}

static void release(void *ctx) {
  Receiver *receiver = ctx;
  receiver->releases++;
}

static bool send_fragment(int descriptor, const char *fragment) {
  size_t size = strlen(fragment);
  return write(descriptor, fragment, size) == (ssize_t)size;
}

int main(void) {
  alarm(15);
  int first[2];
  int second[2];
  int foreign[2];
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, first) == 0);
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, second) == 0);
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, foreign) == 0);

  FlightUnixIpcHost *host = flight_create_unix_ipc_host();
  FlightUnixIpcHost *foreign_host = flight_create_unix_ipc_host();
  CHECK(host && foreign_host);
  FlightUnixIpcTarget *first_target = flight_duplicate_unix_ipc_target(host, first[0]);
  FlightUnixIpcTarget *second_target = flight_duplicate_unix_ipc_target(host, second[0]);
  FlightUnixIpcTarget *foreign_target = flight_duplicate_unix_ipc_target(foreign_host, foreign[0]);
  CHECK(first_target && second_target && foreign_target);
  const int flags = fcntl(first[0], F_GETFL);
  CHECK(flags >= 0 && !(flags & O_NONBLOCK));
  CHECK(close(second[0]) == 0 && close(foreign[0]) == 0);

  const char *channel = "topic\nline";
  const char *first_payload = "[1,null,\"hello\\nworld\",{\"ok\":true}]";
  Receiver repeated = {.expected = {first_payload, "[\"second\",[2,3]]"}, .matches = true};
  Receiver once = {.expected = {first_payload}, .matches = true};
  Receiver canceled = {.matches = true};
  Receiver isolated = {.expected = {"[\"foreign\"]"}, .matches = true};
  Receiver self_stopping = {.expected = {"[false]"}, .matches = true};
  FlightUnixIpcMessageSubscription *repeated_subscription =
      flight_on_unix_ipc_message(host, channel, receive, &repeated, release);
  FlightUnixIpcMessageSubscription *once_subscription =
      flight_once_unix_ipc_message(host, channel, receive, &once, release);
  FlightUnixIpcMessageSubscription *canceled_subscription =
      flight_once_unix_ipc_message(host, channel, receive, &canceled, release);
  FlightUnixIpcMessageSubscription *foreign_subscription =
      flight_on_unix_ipc_message(foreign_host, channel, receive, &isolated, release);
  self_stopping.stop_during_callback =
      flight_on_unix_ipc_message(host, "stop", receive, &self_stopping, release);
  CHECK(repeated_subscription && once_subscription && canceled_subscription &&
        foreign_subscription && self_stopping.stop_during_callback);
  CHECK(flight_on_unix_ipc_message(host, channel, NULL, &canceled, release) == NULL);
  CHECK(canceled.releases == 0);
  flight_free_unix_ipc_message_subscription(canceled_subscription);
  flight_free_unix_ipc_message_subscription(canceled_subscription);
  CHECK(canceled.releases == 1);

  CHECK(send_fragment(first[1], "[\"topic\\nline\",[1,null,"));
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 0);
  CHECK(repeated.received == 0 && once.received == 0);
  CHECK(fcntl(first[0], F_GETFL) == flags);
  CHECK(close(first[0]) == 0);
  CHECK(send_fragment(first[1], "\"hello\\nworld\",{\"ok\":true}]]\n[\"other\",[0]]\n"));
  CHECK(send_fragment(second[1], "[\"topic\\nline\",[\"second\",[2,3]]]\n"));
  CHECK(send_fragment(foreign[1], "[\"topic\\nline\",[\"foreign\"]]\n"));
  CHECK(flight_poll_unix_ipc_message(foreign_host, first_target) == -1);
  CHECK(flight_poll_unix_ipc_message(host, foreign_target) == -1);
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 1);
  CHECK(repeated.received == 1 && repeated.matches && repeated.releases == 0);
  CHECK(once.received == 1 && once.matches && once.releases == 1);
  CHECK(canceled.received == 0 && isolated.received == 0);
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 1);
  CHECK(repeated.received == 1 && once.received == 1);
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 0);
  CHECK(flight_poll_unix_ipc_message(host, second_target) == 1);
  CHECK(repeated.received == 2 && repeated.matches && once.received == 1);
  CHECK(flight_poll_unix_ipc_message(foreign_host, foreign_target) == 1);
  CHECK(isolated.received == 1 && isolated.matches && repeated.received == 2);

  CHECK(send_fragment(first[1], "[\"stop\",[false]]\n[\"stop\",[true]]\n"));
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 1);
  CHECK(self_stopping.received == 1 && self_stopping.matches && self_stopping.releases == 1);
  CHECK(flight_poll_unix_ipc_message(host, first_target) == 1);
  CHECK(self_stopping.received == 1);
  flight_free_unix_ipc_message_subscription(repeated_subscription);
  flight_free_unix_ipc_message_subscription(once_subscription);
  CHECK(repeated.releases == 1 && once.releases == 1);
  CHECK(send_fragment(second[1], "[\"topic\\nline\",[\"after unregister\"]]\n"));
  CHECK(flight_poll_unix_ipc_message(host, second_target) == 1);
  CHECK(repeated.received == 2 && once.received == 1 && canceled.received == 0);

  CHECK(send_fragment(second[1], "[\"topic\\nline\",{}]\n"));
  CHECK(flight_poll_unix_ipc_message(host, second_target) == -1);
  CHECK(!flight_close_unix_ipc_target(second_target));
  CHECK(close(first[1]) == 0);
  CHECK(flight_poll_unix_ipc_message(host, first_target) == -1);
  CHECK(!flight_close_unix_ipc_target(first_target));
  CHECK(close(second[1]) == 0 && close(foreign[1]) == 0);
  CHECK(flight_destroy_unix_ipc_host(foreign_host));
  CHECK(isolated.releases == 1);
  CHECK(flight_poll_unix_ipc_message(foreign_host, foreign_target) == -1);
  flight_free_unix_ipc_message_subscription(foreign_subscription);
  CHECK(isolated.releases == 1);
  flight_free_unix_ipc_host(host);
  flight_free_unix_ipc_target(first_target);
  flight_free_unix_ipc_target(second_target);
  flight_free_unix_ipc_target(foreign_target);
  alarm(0);
  puts("flight-ffi Unix IPC receive: ok");
  return 0;
}
