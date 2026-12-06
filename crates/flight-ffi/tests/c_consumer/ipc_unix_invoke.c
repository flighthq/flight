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
      return false;                                                                                \
    }                                                                                              \
  } while (0)

typedef struct {
  FlightUnixIpcTarget *local;
  FlightUnixIpcTarget *peer;
} Connection;

typedef struct {
  unsigned count;
  char *json;
  char *error;
  FlightUnixIpcHost *destroy_on_result;
  bool destroyed;
} Result;

typedef struct {
  FlightUnixIpcInvokeCompletion *pending[3];
  char *args[3];
  unsigned count;
  unsigned releases;
} Handler;

typedef struct {
  unsigned count;
  bool correct;
} Messages;

static bool attach_pair(FlightUnixIpcHost *local, FlightUnixIpcHost *peer, bool invoke,
                        Connection *out) {
  int descriptors[2];
  CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, descriptors) == 0);
  if (invoke) {
    out->local = flight_duplicate_unix_ipc_invoke_target(local, descriptors[0]);
    out->peer = flight_duplicate_unix_ipc_invoke_target(peer, descriptors[1]);
  } else {
    out->local = flight_duplicate_unix_ipc_target(local, descriptors[0]);
    out->peer = flight_duplicate_unix_ipc_target(peer, descriptors[1]);
  }
  CHECK(close(descriptors[0]) == 0 && close(descriptors[1]) == 0);
  return out->local && out->peer;
}

static void free_pair(Connection connection) {
  flight_free_unix_ipc_target(connection.local);
  flight_free_unix_ipc_target(connection.peer);
}

static void complete(void *ctx, void *value, char *error) {
  Result *out = ctx;
  out->count++;
  if (value) {
    out->json = flight_get_json_value_text(value);
    flight_free_json_value(value);
  }
  out->error = error;
  if (out->destroy_on_result) {
    out->destroyed = flight_destroy_unix_ipc_host(out->destroy_on_result);
  }
}

static bool succeeded(Result *result, const char *expected) {
  CHECK(result->count == 1 && !result->error && result->json);
  CHECK(strcmp(result->json, expected) == 0);
  flight_free_string(result->json);
  return true;
}

static bool failed(Result *result, const char *prefix) {
  CHECK(result->count == 1 && !result->json && result->error);
  CHECK(strncmp(result->error, prefix, strlen(prefix)) == 0);
  flight_free_string(result->error);
  return true;
}

static void deferred(void *ctx, void *args, FlightUnixIpcInvokeCompletion *completion) {
  Handler *handler = ctx;
  unsigned index = handler->count++;
  if (index >= 3) {
    flight_free_unix_ipc_invoke_completion(completion);
    return;
  }
  handler->pending[index] = completion;
  handler->args[index] = flight_get_json_value_text(args);
}

static void inline_reply(void *ctx, void *args, FlightUnixIpcInvokeCompletion *completion) {
  bool *settled = ctx;
  *settled = flight_complete_unix_ipc_invoke(completion, args);
}

static void release_handler(void *ctx) {
  Handler *handler = ctx;
  handler->releases++;
}

static void observe_message(void *ctx, void *args) {
  Messages *messages = ctx;
  char *json = flight_get_json_value_text(args);
  messages->count++;
  messages->correct = messages->correct && json && strcmp(json, "[17,null]") == 0;
  if (json) {
    flight_free_string(json);
  }
}

static bool check_invoke_frame(int descriptor, unsigned id) {
  char expected[80];
  int length = snprintf(expected, sizeof expected, "[\"invoke\",\"%u\",\"never\",[]]\n", id);
  CHECK(length > 0 && (size_t)length < sizeof expected);
  for (int index = 0; index < length; ++index) {
    char byte;
    CHECK(read(descriptor, &byte, 1) == 1 && byte == expected[index]);
  }
  return true;
}

static bool correlated_calls(void) {
  FlightUnixIpcHost *local = flight_create_unix_ipc_host();
  FlightUnixIpcHost *peer = flight_create_unix_ipc_host();
  CHECK(local && peer);
  Connection first, second, legacy;
  CHECK(attach_pair(local, peer, true, &first));
  CHECK(attach_pair(local, peer, true, &second));
  CHECK(attach_pair(local, peer, false, &legacy));

  Messages messages = {0, true};
  FlightUnixIpcMessageSubscription *invoke_channel =
      flight_on_unix_ipc_message(peer, "invoke", observe_message, &messages, NULL);
  FlightUnixIpcMessageSubscription *reply_channel =
      flight_on_unix_ipc_message(peer, "reply", observe_message, &messages, NULL);
  void *message = flight_create_json_value("[17,null]");
  CHECK(invoke_channel && reply_channel && message);
  flight_send_unix_ipc_message(legacy.local, "invoke", message);
  flight_send_unix_ipc_message(legacy.local, "reply", message);
  flight_send_unix_ipc_message(first.local, "invoke", message);
  flight_send_unix_ipc_message(first.local, "reply", message);
  CHECK(flight_poll_unix_ipc_message(peer, legacy.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(peer, legacy.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(messages.count == 4 && messages.correct);
  flight_free_json_value(message);
  flight_free_unix_ipc_message_subscription(invoke_channel);
  flight_free_unix_ipc_message_subscription(reply_channel);

  Result refused = {0};
  flight_invoke_unix_ipc(legacy.local, "calculate", NULL, complete, &refused);
  CHECK(failed(&refused, "invalid argument"));
  CHECK(flight_poll_unix_ipc_message(peer, legacy.peer) == 0);

  Handler handler = {0};
  FlightUnixIpcInvokeRegistration *registration =
      flight_on_unix_ipc_invoke(peer, "calculate", deferred, &handler, release_handler);
  CHECK(registration);
  Result a = {0}, b = {0}, c = {0};
  void *args = flight_create_json_value("[1,null,\"line\\n\",{\"ok\":true}]");
  CHECK(args);
  flight_invoke_unix_ipc(first.local, "calculate", args, complete, &a);
  flight_invoke_unix_ipc(first.local, "calculate", NULL, complete, &b);
  flight_invoke_unix_ipc(second.local, "calculate", args, complete, &c);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(peer, second.peer) == 1);
  CHECK(handler.count == 3 && handler.pending[0] && handler.pending[1] && handler.pending[2]);
  CHECK(handler.args[0] && strcmp(handler.args[0], "[1,null,\"line\\n\",{\"ok\":true}]") == 0);
  CHECK(handler.args[1] && strcmp(handler.args[1], "[]") == 0);
  CHECK(handler.args[2] && strcmp(handler.args[2], handler.args[0]) == 0);
  for (unsigned index = 0; index < 3; ++index) {
    flight_free_string(handler.args[index]);
  }
  CHECK(flight_complete_unix_ipc_invoke(handler.pending[1], NULL));
  CHECK(!flight_complete_unix_ipc_invoke(handler.pending[1], NULL));
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(local, first.local) == 1);
  CHECK(succeeded(&b, "null") && a.count == 0 && c.count == 0);
  CHECK(flight_reject_unix_ipc_invoke(handler.pending[2], "TypeError", "second endpoint"));
  CHECK(flight_poll_unix_ipc_message(peer, second.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(local, second.local) == 1);
  CHECK(failed(&c, "TypeError: second endpoint") && a.count == 0);

  bool inline_settled = false;
  FlightUnixIpcInvokeRegistration *replacement =
      flight_on_unix_ipc_invoke(peer, "calculate", inline_reply, &inline_settled, NULL);
  CHECK(replacement && handler.releases == 1);
  flight_free_unix_ipc_invoke_registration(registration);
  CHECK(handler.releases == 1);
  CHECK(flight_complete_unix_ipc_invoke(handler.pending[0], args));
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(local, first.local) == 1);
  CHECK(succeeded(&a, "[1,null,\"line\\n\",{\"ok\":true}]"));
  flight_free_json_value(args);

  Result kept = {0}, missing = {0};
  flight_invoke_unix_ipc(first.local, "calculate", NULL, complete, &kept);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1 && inline_settled);
  CHECK(flight_poll_unix_ipc_message(local, first.local) == 1);
  CHECK(succeeded(&kept, "[]"));
  flight_free_unix_ipc_invoke_registration(replacement);
  flight_invoke_unix_ipc(first.local, "calculate", NULL, complete, &missing);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1);
  CHECK(flight_poll_unix_ipc_message(local, first.local) == 1);
  CHECK(failed(&missing, "NotSupportedError: "));
  free_pair(first);
  free_pair(second);
  free_pair(legacy);
  flight_free_unix_ipc_host(local);
  flight_free_unix_ipc_host(peer);
  return true;
}

static bool malformed_frames_and_limit(void) {
  FlightUnixIpcHost *host = flight_create_unix_ipc_host();
  CHECK(host);
  for (unsigned test = 0; test < 4; ++test) {
    int pair[2];
    CHECK(socketpair(AF_UNIX, SOCK_STREAM, 0, pair) == 0);
    FlightUnixIpcTarget *target = test == 0 ? flight_duplicate_unix_ipc_target(host, pair[0])
                                           : flight_duplicate_unix_ipc_invoke_target(host, pair[0]);
    CHECK(target && close(pair[0]) == 0);
    const char *request = "[\"invoke\",\"1\",\"missing\",[]]\n";
    if (test == 2) {
      CHECK(write(pair[1], request, strlen(request)) == (ssize_t)strlen(request));
      CHECK(flight_poll_unix_ipc_message(host, target) == 1);
    }
    if (test == 3) {
      Result pending[65] = {{0}};
      for (unsigned index = 0; index < 64; ++index) {
        flight_invoke_unix_ipc(target, "never", NULL, complete, &pending[index]);
        CHECK(check_invoke_frame(pair[1], index + 1));
      }
      flight_invoke_unix_ipc(target, "never", NULL, complete, &pending[64]);
      CHECK(failed(&pending[64], "Error: Unix IPC pending invoke limit"));
      const char *unknown = "[\"reply\",\"900\",true,null]\n";
      CHECK(write(pair[1], unknown, strlen(unknown)) == (ssize_t)strlen(unknown));
      CHECK(flight_poll_unix_ipc_message(host, target) == 1);
      for (unsigned index = 0; index < 64; ++index) {
        CHECK(pending[index].count == 0);
      }
      CHECK(close(pair[1]) == 0);
      CHECK(flight_poll_unix_ipc_message(host, target) == -1);
      for (unsigned index = 0; index < 64; ++index) {
        CHECK(failed(&pending[index], "NotReadableError: "));
      }
    } else {
      const char *invalid = test == 1 ? "[\"invoke\",\"01\",\"missing\",[]]\n" : request;
      CHECK(write(pair[1], invalid, strlen(invalid)) == (ssize_t)strlen(invalid));
      CHECK(flight_poll_unix_ipc_message(host, target) == -1);
      CHECK(close(pair[1]) == 0);
    }
    CHECK(!flight_close_unix_ipc_target(target));
    flight_free_unix_ipc_target(target);
  }
  flight_free_unix_ipc_host(host);
  return true;
}

static bool reentrant_teardown(void) {
  FlightUnixIpcHost *local = flight_create_unix_ipc_host();
  FlightUnixIpcHost *peer = flight_create_unix_ipc_host();
  CHECK(local && peer);
  Connection first, second;
  CHECK(attach_pair(local, peer, true, &first));
  CHECK(attach_pair(local, peer, true, &second));
  Handler handler = {0};
  bool inline_settled = false;
  FlightUnixIpcInvokeRegistration *slow =
      flight_on_unix_ipc_invoke(peer, "slow", deferred, &handler, release_handler);
  FlightUnixIpcInvokeRegistration *fast =
      flight_on_unix_ipc_invoke(peer, "fast", inline_reply, &inline_settled, NULL);
  CHECK(slow && fast);
  Result pending = {0}, destroy = {.destroy_on_result = local};
  flight_invoke_unix_ipc(second.local, "slow", NULL, complete, &pending);
  CHECK(flight_poll_unix_ipc_message(peer, second.peer) == 1);
  CHECK(handler.count == 1 && handler.pending[0] && handler.args[0]);
  flight_free_string(handler.args[0]);
  flight_invoke_unix_ipc(first.local, "fast", NULL, complete, &destroy);
  CHECK(flight_poll_unix_ipc_message(peer, first.peer) == 1 && inline_settled);
  CHECK(flight_poll_unix_ipc_message(local, first.local) == 1);
  CHECK(succeeded(&destroy, "[]") && destroy.destroyed);
  CHECK(failed(&pending, "NotReadableError: "));
  CHECK(flight_poll_unix_ipc_message(peer, second.peer) == -1);
  CHECK(!flight_complete_unix_ipc_invoke(handler.pending[0], NULL));
  CHECK(pending.count == 1);
  flight_free_unix_ipc_invoke_registration(slow);
  flight_free_unix_ipc_invoke_registration(fast);
  CHECK(handler.releases == 1);
  free_pair(first);
  free_pair(second);
  flight_free_unix_ipc_host(local);
  flight_free_unix_ipc_host(peer);
  return true;
}

int main(void) {
  alarm(15);
  if (!correlated_calls() || !malformed_frames_and_limit() || !reentrant_teardown()) {
    return 1;
  }
  alarm(0);
  puts("flight-ffi Unix IPC invoke: ok");
  return 0;
}
