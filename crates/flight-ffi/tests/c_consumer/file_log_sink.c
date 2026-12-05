// A C caller implements a log transport, installs a file log sink that owns it, logs a line through
// the sink, and destroys the sink: flush and destroy settle their completions, during the call or
// later from another thread, and each operation's context is released exactly once. An alarm bounds
// the whole program, so a teardown that never settles fails instead of hanging.

#define _POSIX_C_SOURCE 200809L

#include <pthread.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include "flight_ffi.h"

#define DELIVERY_OPERATING_SYSTEM 1u
#define REASON_ALREADY_DESTROYED 0u
#define REASON_DESTROYED 1u

struct transport_context {
  pthread_mutex_t lock;
  int writes;
  bool saw_hello;
  int flushes;
  int destroys;
  int write_releases;
  int flush_releases;
  int destroy_releases;
};

struct destroy_result {
  pthread_mutex_t lock;
  pthread_cond_t settled;
  int calls;
  uint32_t reason;
  bool errored;
};

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "file log sink: %s\n", message);
  }
  return condition;
}

static void pause_ms(long ms) {
  struct timespec pause = {0, ms * 1000 * 1000};
  nanosleep(&pause, NULL);
}

// The header declares the line bytes and the retry_after_ms out pointer as void *.
static uint32_t write_line(void *ctx, void *bytes, size_t len, void *retry_after_ms) {
  struct transport_context *context = ctx;
  const uint8_t *line = bytes;
  (void)retry_after_ms;
  pthread_mutex_lock(&context->lock);
  context->writes += 1;
  for (size_t i = 0; i + 5 <= len; i++) {
    if (memcmp(line + i, "hello", 5) == 0) {
      context->saw_hello = true;
    }
  }
  pthread_mutex_unlock(&context->lock);
  return 0;
}

// Settled during the call.
static void flush_now(void *ctx, void *completion) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->flushes += 1;
  pthread_mutex_unlock(&context->lock);
  flight_complete_log_transport_flush(completion, DELIVERY_OPERATING_SYSTEM);
}

static void *settle_flush_later(void *completion) {
  pause_ms(50);
  flight_complete_log_transport_flush(completion, DELIVERY_OPERATING_SYSTEM);
  return NULL;
}

// Settled later from another thread. The sink's teardown is a shared future that wakes its waiters
// under its own lock, so the settle must not re-poll the teardown on that call stack.
static void flush_later(void *ctx, void *completion) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->flushes += 1;
  pthread_mutex_unlock(&context->lock);
  pthread_t thread;
  pthread_create(&thread, NULL, settle_flush_later, completion);
  pthread_detach(thread);
}

static void destroy_now(void *ctx, void *completion) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->destroys += 1;
  pthread_mutex_unlock(&context->lock);
  flight_complete_log_transport_destroy(completion, false);
}

static void release_write(void *ctx) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->write_releases += 1;
  pthread_mutex_unlock(&context->lock);
}

static void release_flush(void *ctx) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->flush_releases += 1;
  pthread_mutex_unlock(&context->lock);
}

static void release_destroy(void *ctx) {
  struct transport_context *context = ctx;
  pthread_mutex_lock(&context->lock);
  context->destroy_releases += 1;
  pthread_mutex_unlock(&context->lock);
}

static void destroyed(void *ctx, void *outcome, char *error) {
  struct destroy_result *result = ctx;
  pthread_mutex_lock(&result->lock);
  result->calls += 1;
  result->errored = error != NULL;
  result->reason = outcome != NULL ? flight_get_file_log_sink_destroy_outcome_reason(outcome) : 99u;
  pthread_cond_signal(&result->settled);
  pthread_mutex_unlock(&result->lock);
  flight_free_file_log_sink_destroy_outcome(outcome);
  flight_free_string(error);
}

// Waits up to 30 seconds for the destroy to settle; returns whether it settled exactly once.
static bool wait_destroyed(struct destroy_result *result) {
  struct timespec deadline;
  clock_gettime(CLOCK_REALTIME, &deadline);
  deadline.tv_sec += 30;
  pthread_mutex_lock(&result->lock);
  int status = 0;
  while (result->calls == 0 && status == 0) {
    status = pthread_cond_timedwait(&result->settled, &result->lock, &deadline);
  }
  bool settled = result->calls == 1;
  pthread_mutex_unlock(&result->lock);
  return settled;
}

static int releases(struct transport_context *context) {
  pthread_mutex_lock(&context->lock);
  int total = context->write_releases + context->flush_releases + context->destroy_releases;
  pthread_mutex_unlock(&context->lock);
  return total;
}

// Runs one sink over a transport whose flush settles through flush_fn; mode names it in failures.
static bool run_sink(void (*flush_fn)(void *, void *), const char *mode) {
  bool ok = true;
  fprintf(stderr, "file log sink: %s flush\n", mode);
  struct transport_context context = {0};
  pthread_mutex_init(&context.lock, NULL);

  void *operations = flight_create_log_transport_operations();
  ok &= check(!flight_set_log_transport_operations_write(operations, NULL, &context, release_write) &&
                  !flight_set_log_transport_operations_write(NULL, write_line, &context, release_write),
              "a NULL record or operation is refused without a release");
  ok &= check(flight_set_log_transport_operations_write(operations, write_line, &context, release_write) &&
                  flight_set_log_transport_operations_flush(operations, flush_fn, &context, release_flush) &&
                  flight_set_log_transport_operations_destroy(operations, destroy_now, &context, release_destroy),
              "the three operations are supplied");
  void *transport = flight_create_log_transport(operations);
  ok &= check(transport != NULL && flight_create_log_transport(NULL) == NULL,
              "the operations move into a transport");

  void *state = flight_create_log_state();
  void *file_sink = flight_create_file_log_sink(state, transport, NULL);
  ok &= check(file_sink != NULL, "the file sink takes the transport");
  void *sink = flight_get_file_log_sink_sink(file_sink);
  flight_add_log_sink(state, sink);
  flight_free_log_sink(sink);

  void *data = flight_create_log_data_from_message("hello from C");
  void *message = flight_create_log_data_or_provider_from_data(data);
  flight_free_log_data(data);
  flight_log_info(state, 0.0, message, "test");
  ok &= check(context.writes == 1 && context.saw_hello, "the logged line reaches the C write");

  struct destroy_result result = {0};
  pthread_mutex_init(&result.lock, NULL);
  pthread_cond_init(&result.settled, NULL);
  flight_destroy_file_log_sink(state, file_sink, destroyed, &result);
  ok &= check(wait_destroyed(&result) && !result.errored && result.reason == REASON_DESTROYED,
              "destroy flushes, then reports the transport destroyed");
  ok &= check(context.flushes == 1 && context.destroys == 1, "teardown flushes once and destroys once");

  struct destroy_result again = {0};
  pthread_mutex_init(&again.lock, NULL);
  pthread_cond_init(&again.settled, NULL);
  flight_destroy_file_log_sink(state, file_sink, destroyed, &again);
  ok &= check(wait_destroyed(&again) && again.reason == REASON_ALREADY_DESTROYED &&
                  context.flushes == 1,
              "a second destroy reports already destroyed without touching the transport");

  flight_free_file_log_sink_ref(file_sink);
  flight_free_log_state_ref(state);
  for (int attempt = 0; attempt < 300 && releases(&context) < 3; attempt++) {
    pause_ms(10);
  }
  ok &= check(context.write_releases == 1 && context.flush_releases == 1 &&
                  context.destroy_releases == 1,
              "each operation context is released exactly once");

  pthread_cond_destroy(&again.settled);
  pthread_mutex_destroy(&again.lock);
  pthread_cond_destroy(&result.settled);
  pthread_mutex_destroy(&result.lock);
  pthread_mutex_destroy(&context.lock);
  return ok;
}

int main(void) {
  // A teardown that never settles fails the program here instead of hanging its caller.
  alarm(120);
  bool ok = run_sink(flush_now, "synchronous");
  ok &= run_sink(flush_later, "deferred");
  if (!ok) {
    return 1;
  }
  printf("flight-ffi file log sink: ok\n");
  return 0;
}
