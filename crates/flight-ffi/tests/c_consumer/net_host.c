/* Strict C coverage for the net host section of the header: options, the opaque host, the HTTP
 * capability it lends, real HTTP GETs through the SDK's own net consumers against a server the test
 * started on loopback (argv[1] is its base URL), the canonical failure texts, and destruction. Every
 * call on a destroyed, repeated, unknown or foreign handle must fail closed, and a destroyed host's
 * capability must be refused before any request leaves the process. The host's reachability
 * capability probes the same server through flight_detect_connectivity_reachability. */

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                          \
  do {                                                                                            \
    if (!(condition)) {                                                                           \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                   \
    }                                                                                             \
  } while (0)

/* The served payload lengths and bytes, which the test's loopback server generates the same way. */
#define TEXT_LENGTH 70001u
#define BYTES_LENGTH 65537u

static char expected_text_byte(size_t index) {
  return (char)('a' + (char)((index * 7u) % 26u));
}

/* One pending completion: the callback runs on the request's worker thread. */
typedef struct Completion {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  void *value;
  char *error;
} Completion;

static void init_completion(Completion *completion) {
  pthread_mutex_init(&completion->lock, NULL);
  pthread_cond_init(&completion->settled, NULL);
  completion->calls = 0;
  completion->value = NULL;
  completion->error = NULL;
}

static void destroy_completion(Completion *completion) {
  pthread_cond_destroy(&completion->settled);
  pthread_mutex_destroy(&completion->lock);
}

static void settle(void *ctx, void *value, char *error) {
  Completion *completion = ctx;
  pthread_mutex_lock(&completion->lock);
  completion->calls += 1;
  completion->value = value;
  completion->error = error;
  pthread_cond_signal(&completion->settled);
  pthread_mutex_unlock(&completion->lock);
}

static void complete_text(void *ctx, char *value, char *error) {
  settle(ctx, value, error);
}

static void complete_bytes(void *ctx, void *value, char *error) {
  settle(ctx, value, error);
}

/* Waits up to 30 seconds for the completion; returns whether it settled. */
static bool wait_for(Completion *completion) {
  struct timespec deadline;
  clock_gettime(CLOCK_REALTIME, &deadline);
  deadline.tv_sec += 30;
  pthread_mutex_lock(&completion->lock);
  int status = 0;
  while (completion->calls == 0 && status == 0) {
    status = pthread_cond_timedwait(&completion->settled, &completion->lock, &deadline);
  }
  bool settled = completion->calls == 1;
  pthread_mutex_unlock(&completion->lock);
  return settled;
}

static char *join_url(const char *base, const char *path) {
  size_t length = strlen(base) + strlen(path) + 1;
  char *url = malloc(length);
  if (url != NULL) {
    snprintf(url, length, "%s%s", base, path);
  }
  return url;
}

static bool take_string_equal(char *text, const char *expected) {
  bool equal = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return equal;
}

static int check_options(void) {
  void *options = flight_create_net_host_options();
  CHECK(options != NULL);
  CHECK(flight_get_net_host_options_max_idle_connections(options) == 10);
  CHECK(flight_get_net_host_options_redirect_limit(options) == 20);
  CHECK(flight_set_net_host_options_max_idle_connections(options, 2) == 2);
  CHECK(flight_set_net_host_options_redirect_limit(options, 3) == 3);
  CHECK(flight_get_net_host_options_max_idle_connections(options) == 2);
  CHECK(flight_get_net_host_options_redirect_limit(options) == 3);
  CHECK(flight_get_net_host_options_redirect_limit(NULL) == 0);
  CHECK(flight_set_net_host_options_redirect_limit(NULL, 9) == 0);
  FlightNetHost *host = flight_create_net_host(options);
  flight_free_net_host_options(options);
  flight_free_net_host_options(NULL);
  CHECK(host != NULL);
  CHECK(!flight_is_net_host_destroyed(host));
  flight_destroy_net_host(host);
  CHECK(flight_is_net_host_destroyed(host));
  return 0;
}

static int check_failure_texts(void) {
  CHECK(take_string_equal(flight_get_net_host_response_status_text(0), "aborted"));
  CHECK(take_string_equal(flight_get_net_host_response_status_text(2), "host destroyed"));
  CHECK(take_string_equal(flight_get_net_host_response_status_text(11), "network error"));
  CHECK(flight_get_net_host_response_status_text(12) == NULL);
  CHECK(flight_explain_net_host_response(NULL) == NULL);
  CHECK(flight_get_net_host_response_explanation_reason(NULL) == 4294967295u);
  CHECK(flight_get_net_host_response_explanation_url(NULL) == NULL);
  flight_free_net_host_response_explanation(NULL);
  return 0;
}

static void complete_response(void *ctx, void *value, char *error) {
  settle(ctx, value, error);
}

/* Builds a GET request for base + path with the given response type, sends it through
 * flight_send_net_request on the lent capability, and returns the owned response, or NULL. */
static void *send_get(void *http, void *state, const char *url, uint32_t response_type) {
  void *request = flight_create_net_request();
  if (request == NULL || !flight_set_net_request_method(request, "GET") ||
      !flight_set_net_request_url(request, url) ||
      !flight_set_net_request_response_type(request, response_type)) {
    flight_free_net_request_ref(request);
    return NULL;
  }
  Completion sent;
  init_completion(&sent);
  flight_send_net_request(http, request, NULL, state, complete_response, &sent);
  bool settled = wait_for(&sent);
  flight_free_net_request_ref(request);
  void *response = sent.value;
  char *error = sent.error;
  destroy_completion(&sent);
  if (!settled || error != NULL) {
    flight_free_string(error);
    flight_free_net_response_ref(response);
    return NULL;
  }
  return response;
}

/* A request authored field by field from C and sent through the SDK's own send. */
static int check_send(const char *base, void *http, void *state) {
  void *request = flight_create_net_request();
  CHECK(request != NULL);
  CHECK(take_string_equal(flight_get_net_request_method(request), ""));
  CHECK(take_string_equal(flight_get_net_request_url(request), ""));
  CHECK(flight_set_net_request_url(request, "http://example.invalid/"));
  CHECK(take_string_equal(flight_get_net_request_url(request), "http://example.invalid/"));
  CHECK(!flight_set_net_request_url(request, NULL));
  CHECK(!flight_set_net_request_method(NULL, "GET"));
  CHECK(flight_get_net_request_url(NULL) == NULL);
  flight_free_net_request_ref(request);

  char *text_url = join_url(base, "/text");
  CHECK(text_url != NULL);
  void *text = send_get(http, state, text_url, 0);
  CHECK(text != NULL);
  CHECK(flight_get_net_response_status(text) == 200);
  CHECK(flight_get_net_response_ok(text));
  CHECK(take_string_equal(flight_get_net_response_status_text(text), "OK"));
  CHECK(take_string_equal(flight_get_net_response_url(text), text_url));
  CHECK(flight_has_net_response_body(text));
  CHECK(flight_get_net_response_body_kind(text) == 0);
  size_t no_length = 7;
  CHECK(!flight_get_net_response_body_buffer(text, NULL, 0, &no_length) && no_length == 7);
  char *body = flight_get_net_response_body_text(text);
  CHECK(body != NULL && strlen(body) == TEXT_LENGTH);
  for (size_t index = 0; index < TEXT_LENGTH; index++) {
    CHECK(body[index] == expected_text_byte(index));
  }
  flight_free_string(body);
  CHECK(flight_explain_net_host_response(text) == NULL);
  flight_free_net_response_ref(text);
  free(text_url);

  char *bytes_url = join_url(base, "/bytes");
  CHECK(bytes_url != NULL);
  void *bytes = send_get(http, state, bytes_url, 2);
  free(bytes_url);
  CHECK(bytes != NULL);
  CHECK(flight_get_net_response_status(bytes) == 200);
  CHECK(flight_get_net_response_body_kind(bytes) == 2);
  CHECK(flight_get_net_response_body_text(bytes) == NULL);
  size_t length = 0;
  CHECK(flight_get_net_response_body_buffer(bytes, NULL, 0, &length) && length == BYTES_LENGTH);
  uint8_t *received = malloc(BYTES_LENGTH);
  CHECK(received != NULL);
  CHECK(flight_get_net_response_body_buffer(bytes, received, BYTES_LENGTH, &length));
  for (size_t index = 0; index < BYTES_LENGTH; index++) {
    CHECK(received[index] == (uint8_t)(index * 31u + 7u));
  }
  free(received);
  flight_free_net_response_ref(bytes);

  /* A transport failure is a status-0 response the host explains; it never reaches the server. */
  void *failed = send_get(http, state, "ftp://127.0.0.1/unsupported", 0);
  CHECK(failed != NULL);
  CHECK(flight_get_net_response_status(failed) == 0);
  CHECK(!flight_has_net_response_body(failed));
  CHECK(flight_get_net_response_body_kind(failed) == -1);
  void *explanation = flight_explain_net_host_response(failed);
  CHECK(explanation != NULL);
  CHECK(flight_get_net_host_response_explanation_reason(explanation) == 4);
  CHECK(take_string_equal(flight_get_net_host_response_explanation_url(explanation),
                          "ftp://127.0.0.1/unsupported"));
  flight_free_net_host_response_explanation(explanation);
  flight_free_net_response_ref(failed);
  return 0;
}

static int check_loopback_fetch(const char *base) {
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(host != NULL);
  void *http = flight_get_net_host_capability(host);
  CHECK(http != NULL);
  CHECK(flight_get_net_host_capability(host) == http);
  void *state = flight_create_net_state();
  CHECK(state != NULL);

  char *text_url = join_url(base, "/text");
  CHECK(text_url != NULL);
  Completion text;
  init_completion(&text);
  flight_load_text(http, text_url, NULL, state, complete_text, &text);
  CHECK(wait_for(&text));
  CHECK(text.error == NULL);
  char *body = text.value;
  CHECK(body != NULL);
  CHECK(strlen(body) == TEXT_LENGTH);
  for (size_t index = 0; index < TEXT_LENGTH; index++) {
    CHECK(body[index] == expected_text_byte(index));
  }
  flight_free_string(body);
  destroy_completion(&text);
  free(text_url);

  char *bytes_url = join_url(base, "/bytes");
  CHECK(bytes_url != NULL);
  Completion bytes;
  init_completion(&bytes);
  flight_load_bytes(http, bytes_url, NULL, state, complete_bytes, &bytes);
  CHECK(wait_for(&bytes));
  CHECK(bytes.error == NULL);
  CHECK(bytes.value != NULL);
  CHECK(flight_get_array_buffer_view_byte_offset(bytes.value) == 0);
  CHECK(flight_get_array_buffer_view_byte_length(bytes.value) == BYTES_LENGTH);
  flight_free_array_buffer_view(bytes.value);
  destroy_completion(&bytes);
  free(bytes_url);

  CHECK(check_send(base, http, state) == 0);

  /* A 404 is an ordinary response, which the text loader reports as no body. */
  char *missing_url = join_url(base, "/missing");
  CHECK(missing_url != NULL);
  Completion missing;
  init_completion(&missing);
  flight_load_text(http, missing_url, NULL, state, complete_text, &missing);
  CHECK(wait_for(&missing));
  CHECK(missing.value == NULL);
  CHECK(missing.error == NULL);
  destroy_completion(&missing);

  /* A destroyed host's capability, and a forged one, are refused before anything is sent: the
   * callback completes once with a refusal and no value. */
  flight_destroy_net_host(host);
  flight_destroy_net_host(host);
  CHECK(flight_is_net_host_destroyed(host));
  CHECK(flight_get_net_host_capability(host) == NULL);
  void *forged = (void *)(uintptr_t)0x10037u;
  void *refused_capabilities[2] = {http, forged};
  for (size_t index = 0; index < 2; index++) {
    Completion refused;
    init_completion(&refused);
    flight_load_text(refused_capabilities[index], missing_url, NULL, state, complete_text, &refused);
    CHECK(wait_for(&refused));
    CHECK(refused.value == NULL);
    CHECK(refused.error != NULL);
    flight_free_string(refused.error);
    destroy_completion(&refused);
  }
  CHECK(flight_get_net_host_capability(NULL) == NULL);
  CHECK(flight_is_net_host_destroyed(NULL));
  flight_destroy_net_host(NULL);
  free(missing_url);
  flight_free_net_state(state);
  return 0;
}

/* One reachability probe through flight_detect_connectivity_reachability: out is lent to the
 * operation and handed back as the completion value. */
static bool probe(void *out, void *capability, const char *url, float timeout, Completion *done) {
  void *options = flight_create_connectivity_reachability_options(url, timeout);
  if (options == NULL) {
    return false;
  }
  init_completion(done);
  flight_detect_connectivity_reachability(out, capability, options, settle, done);
  flight_free_connectivity_reachability_options(options);
  return wait_for(done);
}

/* The native reachability provider a net host lends: a HEAD through the host's own pool against the
 * loopback server is reachable on 2xx with a measured latency, a 404 is a measured unreachable
 * response, a refused connection and a destroyed host are unreachable with latency -1, and a NULL
 * capability is refused before out is touched. */
static int check_reachability(const char *base) {
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(host != NULL);
  void *capability = flight_create_net_host_reachability_capability(host);
  CHECK(capability != NULL);
  void *out = flight_create_connectivity_reachability();
  CHECK(out != NULL);
  CHECK(!flight_get_connectivity_reachability_reachable(out));
  CHECK(flight_get_connectivity_reachability_latency(out) == -1.0f);

  char *text_url = join_url(base, "/text");
  char *missing_url = join_url(base, "/missing");
  CHECK(text_url != NULL && missing_url != NULL);
  Completion done;
  CHECK(probe(out, capability, text_url, 5000.0f, &done));
  CHECK(done.value == out);
  CHECK(done.error == NULL);
  CHECK(flight_get_connectivity_reachability_reachable(out));
  CHECK(flight_get_connectivity_reachability_latency(out) >= 0.0f);
  destroy_completion(&done);

  CHECK(probe(out, capability, missing_url, 5000.0f, &done));
  CHECK(done.value == out);
  CHECK(done.error == NULL);
  CHECK(!flight_get_connectivity_reachability_reachable(out));
  CHECK(flight_get_connectivity_reachability_latency(out) >= 0.0f);
  destroy_completion(&done);

  CHECK(probe(out, capability, "http://127.0.0.1:1/", 5000.0f, &done));
  CHECK(done.value == out);
  CHECK(done.error == NULL);
  CHECK(!flight_get_connectivity_reachability_reachable(out));
  CHECK(flight_get_connectivity_reachability_latency(out) == -1.0f);
  destroy_completion(&done);

  CHECK(flight_set_connectivity_reachability_latency(out, 7.0f) == 7.0f);
  CHECK(probe(out, NULL, text_url, 5000.0f, &done));
  CHECK(done.value == NULL);
  CHECK(done.error != NULL);
  flight_free_string(done.error);
  CHECK(flight_get_connectivity_reachability_latency(out) == 7.0f);
  destroy_completion(&done);

  flight_destroy_net_host(host);
  CHECK(flight_create_net_host_reachability_capability(host) == NULL);
  CHECK(probe(out, capability, text_url, 5000.0f, &done));
  CHECK(done.value == out);
  CHECK(done.error == NULL);
  CHECK(!flight_get_connectivity_reachability_reachable(out));
  CHECK(flight_get_connectivity_reachability_latency(out) == -1.0f);
  destroy_completion(&done);

  flight_free_net_host_reachability_capability(capability);
  flight_free_net_host_reachability_capability(NULL);
  flight_free_connectivity_reachability(out);
  free(text_url);
  free(missing_url);
  return 0;
}

static int check_socket_hostname_resolution(void) {
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(host != NULL);
  void *resolver = flight_create_net_host_socket_resolution_capability(host);
  CHECK(resolver != NULL);

  Completion resolved;
  init_completion(&resolved);
  flight_resolve_socket_hostname(resolver, "127.0.0.1", settle, &resolved);
  CHECK(wait_for(&resolved));
  CHECK(resolved.error == NULL && flight_vec_string_len(resolved.value) == 1);
  CHECK(take_string_equal(flight_vec_string_get(resolved.value, 0), "127.0.0.1"));
  flight_vec_string_free(resolved.value);
  destroy_completion(&resolved);

  Completion absent;
  init_completion(&absent);
  flight_resolve_socket_hostname(NULL, "localhost", settle, &absent);
  CHECK(wait_for(&absent));
  CHECK(absent.value == NULL && absent.error != NULL);
  CHECK(strstr(absent.error, "host.socket.resolution is absent") != NULL);
  flight_free_string(absent.error);
  destroy_completion(&absent);

  flight_destroy_net_host(host);
  CHECK(flight_create_net_host_socket_resolution_capability(host) == NULL);
  Completion closed;
  init_completion(&closed);
  flight_resolve_socket_hostname(resolver, "127.0.0.1", settle, &closed);
  flight_free_net_host_socket_resolution_capability(resolver);
  CHECK(wait_for(&closed));
  CHECK(closed.value == NULL && closed.error != NULL);
  CHECK(strstr(closed.error, "net host is closed") != NULL);
  flight_free_string(closed.error);
  destroy_completion(&closed);
  return 0;
}

typedef struct UdpReceipt {
  Completion done;
  bool loopback;
  uint16_t port;
} UdpReceipt;

static void receive_datagram(void *context, const void *datagram) {
  UdpReceipt *receipt = context;
  receipt->loopback = take_string_equal(flight_get_udp_datagram_host(datagram), "127.0.0.1");
  receipt->port = flight_get_udp_datagram_port(datagram);
  settle(&receipt->done, flight_get_udp_datagram_data(datagram), NULL);
}

static void receive_udp_close(void *context) {
  settle(context, NULL, NULL);
}

static int check_udp_loopback(void) {
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(host != NULL);
  void *capability = flight_create_net_host_socket_datagram_capability(host);
  void *options = flight_create_udp_socket_options("127.0.0.1", 0);
  CHECK(capability != NULL && options != NULL);
  CHECK(flight_bind_udp_socket(NULL, options) == NULL);
  void *first = flight_bind_udp_socket(capability, options);
  void *second = flight_bind_udp_socket(capability, options);
  CHECK(first != NULL && second != NULL);
  CHECK(take_string_equal(flight_get_udp_socket_local_host(second), "127.0.0.1"));
  uint16_t second_port = flight_get_udp_socket_local_port(second);
  CHECK(second_port != 0);

  void *datagrams = flight_retain_udp_socket_on_udp_datagram(second);
  void *close = flight_retain_udp_socket_on_udp_socket_close(second);
  CHECK(datagrams != NULL && close != NULL);
  UdpReceipt receipt;
  init_completion(&receipt.done);
  Completion closed;
  init_completion(&closed);
  void *packet_connection = flight_connect_udp_datagram_signal(
      datagrams, receive_datagram, &receipt, NULL, 0, false, NULL);
  void *close_connection = flight_connect_unit_signal(
      close, receive_udp_close, &closed, NULL, 0, false, NULL);
  CHECK(packet_connection != NULL && close_connection != NULL);

  uint8_t sent[] = {0, 4, 255, 8};
  void *payload = flight_create_array_buffer_view_from_bytes(sent, sizeof sent);
  CHECK(payload != NULL);
  CHECK(flight_send_udp_datagram(first, "127.0.0.1", second_port, payload));
  CHECK(wait_for(&receipt.done));
  CHECK(receipt.loopback && receipt.port == flight_get_udp_socket_local_port(first));
  uint8_t received[sizeof sent];
  CHECK(flight_read_array_buffer_view_bytes(receipt.done.value, 0, received, sizeof received) ==
        sizeof received);
  CHECK(memcmp(sent, received, sizeof sent) == 0);
  flight_free_array_buffer_view(receipt.done.value);

  flight_close_udp_socket(first);
  CHECK(!flight_send_udp_datagram(first, "127.0.0.1", second_port, payload));
  flight_destroy_net_host(host);
  CHECK(wait_for(&closed));
  CHECK(flight_bind_udp_socket(capability, options) == NULL);
  flight_close_udp_socket(second);
  CHECK(closed.calls == 1);

  flight_free_signal_connection(packet_connection);
  flight_free_signal_connection(close_connection);
  flight_free_udp_datagram_signal(datagrams);
  flight_free_unit_signal(close);
  flight_free_array_buffer_view(payload);
  flight_free_udp_socket(first);
  flight_free_udp_socket(second);
  flight_free_udp_socket_options(options);
  flight_free_net_host_socket_datagram_capability(capability);
  destroy_completion(&receipt.done);
  destroy_completion(&closed);
  return 0;
}

static void receive_tcp_connection(void *context, const void *accepted) {
  bool loopback = take_string_equal(flight_get_tcp_socket_accepted_host(accepted), "127.0.0.1");
  void *connection = flight_take_tcp_socket_connection(accepted);
  void *extra = flight_take_tcp_socket_connection(accepted);
  if (!loopback || extra != NULL) {
    flight_free_tcp_socket_connection(connection);
    flight_free_tcp_socket_connection(extra);
    connection = NULL;
  }
  settle(context, connection, NULL);
}

static int check_tcp_loopback(void) {
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(host != NULL);
  void *listen_capability = flight_create_net_host_socket_listener_capability(host);
  void *client_capability = flight_create_net_host_socket_tcp_capability(host);
  void *local = flight_create_tcp_socket_options("127.0.0.1", 0);
  CHECK(listen_capability != NULL && client_capability != NULL && local != NULL);
  CHECK(flight_listen_tcp_socket(NULL, local) == NULL);
  void *listener = flight_listen_tcp_socket(listen_capability, local);
  CHECK(listener != NULL);
  CHECK(take_string_equal(flight_get_tcp_socket_listener_local_host(listener), "127.0.0.1"));
  uint16_t port = flight_get_tcp_socket_listener_local_port(listener);
  CHECK(port != 0);

  void *accept_signal = flight_retain_tcp_socket_listener_on_tcp_socket_accepted(listener);
  CHECK(accept_signal != NULL);
  Completion accepted;
  init_completion(&accepted);
  void *accept_connection = flight_connect_tcp_socket_accepted_signal(
      accept_signal, receive_tcp_connection, &accepted, NULL, 0, true, NULL);
  CHECK(accept_connection != NULL);
  Completion connected;
  init_completion(&connected);
  void *destination = flight_create_tcp_socket_options("127.0.0.1", port);
  CHECK(destination != NULL);
  flight_connect_tcp_socket(client_capability, destination, settle, &connected);
  flight_free_tcp_socket_options(destination);
  CHECK(wait_for(&connected) && connected.error == NULL && connected.value != NULL);
  CHECK(wait_for(&accepted) && accepted.value != NULL);

  /* Closing the listener keeps already accepted streams open. */
  flight_close_tcp_socket_listener(listener);
  const uint8_t sent[] = {5, 0, 8, 255};
  uint8_t received[sizeof sent];
  CHECK(flight_write_tcp_socket(connected.value, sent, sizeof sent) == sizeof sent);
  size_t offset = 0;
  while (offset < sizeof received) {
    size_t count = flight_read_tcp_socket(accepted.value, received + offset, sizeof received - offset);
    CHECK(count > 0 && count <= sizeof received - offset);
    offset += count;
  }
  CHECK(memcmp(received, sent, sizeof sent) == 0);
  flight_close_tcp_socket_connection(connected.value);
  CHECK(flight_read_tcp_socket(accepted.value, received, sizeof received) == 0);
  flight_close_tcp_socket_connection(accepted.value);
  flight_free_tcp_socket_connection(connected.value);
  flight_free_tcp_socket_connection(accepted.value);

  flight_free_signal_connection(accept_connection);
  flight_free_tcp_socket_accepted_signal(accept_signal);
  flight_free_tcp_socket_listener(listener);
  flight_free_tcp_socket_options(local);
  flight_free_net_host_socket_tcp_capability(client_capability);
  flight_free_net_host_socket_listener_capability(listen_capability);
  flight_destroy_net_host(host);
  destroy_completion(&connected);
  destroy_completion(&accepted);
  return 0;
}

static int check_tls_loopback(const char *port_text, const char *certificate_path) {
  char *end;
  long port = strtol(port_text, &end, 10);
  CHECK(*end == '\0' && port > 0 && port <= 65535);
  FILE *file = fopen(certificate_path, "rb");
  CHECK(file != NULL);
  uint8_t bytes[8192];
  size_t length = fread(bytes, 1, sizeof bytes, file);
  CHECK(length > 0 && feof(file));
  fclose(file);
  void *root = flight_create_array_buffer_view_from_bytes(bytes, length);
  FlightNetHost *host = flight_create_net_host(NULL);
  CHECK(root != NULL && host != NULL);
  void *tls = flight_create_net_host_socket_tls_capability(host);
  CHECK(tls != NULL);
  void *wrong_options = flight_create_tls_socket_options("127.0.0.1", (int32_t)port,
                                                         "elsewhere.invalid", root);
  void *options = flight_create_tls_socket_options("127.0.0.1", (int32_t)port, "localhost", root);
  CHECK(wrong_options != NULL && options != NULL);
  flight_free_array_buffer_view(root);

  Completion wrong;
  init_completion(&wrong);
  flight_connect_tls_socket(tls, wrong_options, settle, &wrong);
  flight_free_tls_socket_options(wrong_options);
  CHECK(wait_for(&wrong) && wrong.value == NULL && wrong.error != NULL);
  flight_free_string(wrong.error);
  destroy_completion(&wrong);

  Completion connected;
  init_completion(&connected);
  flight_connect_tls_socket(tls, options, settle, &connected);
  flight_free_tls_socket_options(options);
  CHECK(wait_for(&connected) && connected.error == NULL && connected.value != NULL);
  const uint8_t sent[] = {0, 71, 255, 32, 7, 33};
  CHECK(flight_write_tcp_socket(connected.value, sent, sizeof sent) == sizeof sent);
  uint8_t received[sizeof sent];
  size_t offset = 0;
  while (offset < sizeof received) {
    size_t count = flight_read_tcp_socket(connected.value, received + offset, sizeof received - offset);
    CHECK(count > 0 && count <= sizeof received - offset);
    offset += count;
  }
  CHECK(memcmp(received, sent, sizeof sent) == 0);
  flight_close_tcp_socket_connection(connected.value);
  flight_free_tcp_socket_connection(connected.value);
  destroy_completion(&connected);
  flight_free_net_host_socket_tls_capability(tls);
  flight_destroy_net_host(host);
  return 0;
}

static int check_cookie_loopback(const char *base) {
  FlightNetHost *host = flight_create_net_host(NULL);
  FlightCookieJar *jar = flight_create_cookie_jar("test");
  void *capability = flight_create_net_host_cookie_capability(host, jar);
  CHECK(host != NULL && jar != NULL && capability != NULL);
  flight_free_cookie_jar(jar);

  void *state = flight_create_net_state();
  char *url = join_url(base, "/cookie-start");
  CHECK(state != NULL && url != NULL);
  void *response = send_get(capability, state, url, 0);
  CHECK(response != NULL && flight_get_net_response_status(response) == 200);
  CHECK(take_string_equal(flight_get_net_response_body_text(response), "area=b; root=a"));
  flight_free_net_response_ref(response);
  flight_free_net_host_cookie_capability(capability);
  CHECK(send_get(capability, state, url, 0) == NULL);

  free(url);
  flight_free_net_state(state);
  flight_destroy_net_host(host);
  return 0;
}

int main(int argc, char **argv) {
  if (argc == 3 && strcmp(argv[1], "--cookies") == 0) {
    CHECK(check_cookie_loopback(argv[2]) == 0);
    puts("flight-ffi net cookie transport: ok");
    return 0;
  }
  if (argc == 4 && strcmp(argv[1], "--tls") == 0) {
    CHECK(check_tls_loopback(argv[2], argv[3]) == 0);
    printf("flight-ffi TLS socket: ok\n");
    return 0;
  }
  if (argc != 2) {
    fprintf(stderr, "usage: net_host <loopback base url>\n");
    return 2;
  }
  if (check_options() != 0 || check_failure_texts() != 0 || check_loopback_fetch(argv[1]) != 0 ||
      check_reachability(argv[1]) != 0 || check_socket_hostname_resolution() != 0 ||
      check_udp_loopback() != 0 || check_tcp_loopback() != 0) {
    return 1;
  }
  printf("flight-ffi net host: ok\n");
  return 0;
}
