/* Notification subscriptions are shared Ref handles in C. Detach and dispose are async operations
 * that need no host: each completes exactly once with an owned outcome, a repeated dispose reports
 * already-disposed, and a dispose started with a handle the caller then frees still settles on the
 * same subscription. LeakSanitizer fails the run if a handle or outcome is kept. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

/* NotificationSubscriptionDetachReason and NotificationSubscriptionDisposeReason declaration order. */
enum { DETACH_NOT_ATTACHED = 0 };
enum { DISPOSE_ALREADY_DISPOSED = 0, DISPOSE_OK = 1 };

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi notification subscriptions: FAILED %s\n", what);
    failures += 1;
  }
}

struct Completion {
  int calls;
  long reason;
};

static void complete_detach(void *ctx, void *outcome, char *error) {
  struct Completion *completion = ctx;
  completion->calls += 1;
  check(error == NULL && outcome != NULL, "detach completes with an outcome");
  if (outcome != NULL) {
    completion->reason = (long)flight_get_notification_subscription_detach_outcome_reason(outcome);
    flight_free_notification_subscription_detach_outcome(outcome);
  }
  flight_free_string(error);
}

static void complete_dispose(void *ctx, void *outcome, char *error) {
  struct Completion *completion = ctx;
  completion->calls += 1;
  check(error == NULL && outcome != NULL, "dispose completes with an outcome");
  if (outcome != NULL) {
    completion->reason = (long)flight_get_notification_subscription_dispose_outcome_reason(outcome);
    flight_free_notification_subscription_dispose_outcome(outcome);
  }
  flight_free_string(error);
}

static void complete_refused(void *ctx, void *outcome, char *error) {
  struct Completion *completion = ctx;
  completion->calls += 1;
  check(outcome == NULL && error != NULL, "a refused call completes with an error and no outcome");
  flight_free_string(error);
}

int main(void) {
  void *click = flight_create_notification_click_subscription();
  void *reply = flight_create_notification_reply_subscription();
  check(click != NULL && reply != NULL, "create subscription handles");

  struct Completion detach = {0, -1};
  flight_detach_notification_click_subscription(click, complete_detach, &detach);
  check(detach.calls == 1 && detach.reason == DETACH_NOT_ATTACHED, "an unattached detach is not-attached");

  struct Completion first = {0, -1};
  flight_dispose_notification_click_subscription(click, complete_dispose, &first);
  check(first.calls == 1 && first.reason == DISPOSE_OK, "the first dispose succeeds");
  struct Completion second = {0, -1};
  flight_dispose_notification_click_subscription(click, complete_dispose, &second);
  check(second.calls == 1 && second.reason == DISPOSE_ALREADY_DISPOSED,
        "a repeated dispose reports already-disposed on the same subscription");

  /* The operation owns its own reference, so freeing the caller's handle right after the call is
   * safe whether or not the operation has settled yet. */
  struct Completion released = {0, -1};
  flight_dispose_notification_reply_subscription(reply, complete_dispose, &released);
  flight_free_notification_reply_subscription_ref(reply);
  check(released.calls == 1 && released.reason == DISPOSE_OK, "a released subscription still disposes once");

  struct Completion refused = {0, -1};
  flight_dispose_notification_click_subscription(NULL, complete_refused, &refused);
  check(refused.calls == 1, "a NULL subscription completes once with a refusal");
  flight_free_notification_click_subscription_ref(click);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi notification subscriptions: ok\n");
  return 0;
}
