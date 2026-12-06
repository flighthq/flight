/* Strict C tweening of a 2D node's position and scale. A tween created on a real display object
 * moves x, y, scaleX and scaleY through manager updates, seek, progress, pause and resume,
 * complete, stop and restart. Every write invalidates the node's local transform, so the child's
 * world matrix (read under a translated parent) follows each tweened value with no explicit
 * invalidation by the caller. 3D nodes, unknown keys and NULL handles are refused. */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                        \
  do {                                                                                          \
    if (!(condition)) {                                                                         \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                    \
      return 1;                                                                                 \
    }                                                                                           \
  } while (0)

static const char *const KEYS[] = {"x", "y", "scaleX", "scaleY"};
static const double START[] = {0.0, 0.0, 1.0, 1.0};
static const double END[] = {10.0, 20.0, 2.0, 4.0};
static const double PARENT_X = 100.0;

static bool near(double actual, double expected) { return fabs(actual - expected) < 1e-6; }

/* The node and its world matrix both hold the values the default easing gives at linear time t. */
static int check_at(const FlightNode *child, double t) {
  double eased = (double)flight_ease_out_exponential((float)t);
  double x = START[0] + (END[0] - START[0]) * eased;
  double y = START[1] + (END[1] - START[1]) * eased;
  double scale_x = START[2] + (END[2] - START[2]) * eased;
  double scale_y = START[3] + (END[3] - START[3]) * eased;
  CHECK(near(flight_get_node2d_x(child), x));
  CHECK(near(flight_get_node2d_y(child), y));
  CHECK(near(flight_get_node2d_scale_x(child), scale_x));
  CHECK(near(flight_get_node2d_scale_y(child), scale_y));
  void *world = flight_get_node_world_matrix(child);
  CHECK(world != NULL);
  bool matches = near(flight_get_matrix_tx(world), PARENT_X + x) &&
                 near(flight_get_matrix_ty(world), y) &&
                 near(flight_get_matrix_a(world), scale_x) &&
                 near(flight_get_matrix_d(world), scale_y);
  flight_free_matrix(world);
  CHECK(matches);
  return 0;
}

int main(void) {
  void *manager = flight_create_tween_manager(NULL);
  FlightNode *parent = flight_create_display_object();
  FlightNode *child = flight_create_display_object();
  FlightNode *solid = flight_create_node3d(NULL);
  CHECK(manager != NULL && parent != NULL && child != NULL && solid != NULL);
  FlightNode *added = flight_add_node_child(parent, child);
  CHECK(added != NULL);
  flight_free_node(added);

  /* apply writes immediately and invalidates, so the parent's world translation is current. */
  const char *parent_key[] = {"x"};
  double parent_value[] = {PARENT_X};
  CHECK(flight_apply_node_2d_tween(manager, parent, parent_key, parent_value, 1));
  CHECK(check_at(child, 0.0) == 0);

  /* Refusals: unknown key, non-2D target, NULL handles. Nothing is registered or written. */
  const char *bad_keys[] = {"x", "depth"};
  double bad_values[] = {1.0, 1.0};
  CHECK(flight_create_node_2d_tween(manager, child, 1.0, bad_keys, bad_values, 2, NULL) == NULL);
  CHECK(flight_create_node_2d_tween(manager, solid, 1.0, KEYS, END, 4, NULL) == NULL);
  CHECK(flight_create_node_2d_tween(NULL, child, 1.0, KEYS, END, 4, NULL) == NULL);
  CHECK(!flight_apply_node_2d_tween(manager, child, bad_keys, bad_values, 2));
  CHECK(!flight_has_node_2d_tweens_of(manager, child));
  CHECK(check_at(child, 0.0) == 0);

  /* Create and step. */
  FlightNode2DTween *tween = flight_create_node_2d_tween(manager, child, 1.0, KEYS, END, 4, NULL);
  CHECK(tween != NULL);
  CHECK(flight_has_node_2d_tweens_of(manager, child));
  CHECK(flight_get_node_2d_tween_progress(tween) == 0.0f);
  flight_update_tweens(manager, 0.5);
  CHECK(flight_get_node_2d_tween_progress(tween) == 0.5f);
  CHECK(check_at(child, 0.5) == 0);

  /* Seek and progress move both ways and write the eased values for that time. */
  flight_seek_node_2d_tween(tween, 0.25);
  CHECK(flight_get_node_2d_tween_progress(tween) == 0.25f);
  CHECK(check_at(child, 0.25) == 0);
  flight_set_node_2d_tween_progress(tween, 0.75f);
  CHECK(check_at(child, 0.75) == 0);

  /* Paused tweens ignore updates until resumed. */
  flight_pause_node_2d_tween(tween);
  flight_update_tweens(manager, 0.125);
  CHECK(check_at(child, 0.75) == 0);
  flight_resume_node_2d_tween(tween);
  flight_update_tweens(manager, 0.125);
  CHECK(check_at(child, 0.875) == 0);

  /* Complete writes the end values exactly; the next update sweeps the finished tween from its
   * manager and leaves the node alone. */
  flight_complete_node_2d_tween(tween);
  CHECK(flight_get_node_2d_tween_progress(tween) == 1.0f);
  CHECK(flight_get_node2d_x(child) == END[0] && flight_get_node2d_scale_y(child) == END[3]);
  CHECK(check_at(child, 1.0) == 0);
  flight_update_tweens(manager, 0.5);
  CHECK(!flight_has_node_2d_tweens_of(manager, child));
  CHECK(check_at(child, 1.0) == 0);

  /* Restart writes nothing; the handle then tweens from the node's current values again. */
  CHECK(flight_set_node2d_x(child, 0.0));
  flight_restart_node_2d_tween(tween, false);
  CHECK(flight_get_node_2d_tween_progress(tween) == 0.0f);
  CHECK(flight_get_node2d_x(child) == 0.0 && flight_get_node2d_y(child) == END[1]);
  flight_seek_node_2d_tween(tween, 1.0);
  CHECK(flight_get_node2d_x(child) == END[0] && flight_get_node2d_y(child) == END[1]);
  const char *x_key[] = {"x"};
  double x_start[] = {0.0};

  /* Stopping with complete writes the end values; a stopped tween no longer moves the node. */
  FlightNode2DTween *again = flight_create_node_2d_tween(manager, child, 1.0, x_key, x_start, 1, NULL);
  CHECK(again != NULL);
  flight_update_tweens(manager, 0.5);
  CHECK(flight_get_node2d_x(child) > 0.0 && flight_get_node2d_x(child) < END[0]);
  void *stop = flight_create_stop_tween_options();
  CHECK(flight_set_stop_tween_options_complete(stop, true));
  flight_stop_node_2d_tween(again, stop);
  CHECK(flight_get_node2d_x(child) == 0.0);
  flight_update_tweens(manager, 1.0);
  CHECK(flight_get_node2d_x(child) == 0.0);
  flight_free_stop_tween_options(stop);

  /* Target-wide operations reach every tween on the node: list, pause, resume, then stop the
   * tweens that touch y (completing them) while the x tween keeps running. */
  CHECK(flight_set_node2d_x(child, 0.0) && flight_set_node2d_y(child, 0.0));
  const char *y_key[] = {"y"};
  double x_end[] = {END[0]};
  double y_end[] = {END[1]};
  FlightNode2DTween *move_x = flight_create_node_2d_tween(manager, child, 1.0, x_key, x_end, 1, NULL);
  FlightNode2DTween *move_y = flight_create_node_2d_tween(manager, child, 1.0, y_key, y_end, 1, NULL);
  CHECK(move_x != NULL && move_y != NULL);
  FlightNode2DTweenList *listed = flight_get_node_2d_tweens_of(manager, child);
  CHECK(listed != NULL && flight_get_node_2d_tween_list_len(listed) == 2);
  FlightNode2DTween *first = flight_get_node_2d_tween_list_at(listed, 0);
  CHECK(first != NULL && flight_get_node_2d_tween_list_at(listed, 2) == NULL);
  flight_free_node_2d_tween(first);
  flight_free_node_2d_tween_list(listed);
  CHECK(flight_get_node_2d_tweens_of(manager, solid) == NULL);

  flight_pause_node_2d_tweens(manager, child);
  flight_update_tweens(manager, 0.5);
  CHECK(flight_get_node2d_x(child) == 0.0 && flight_get_node2d_y(child) == 0.0);
  flight_resume_node_2d_tweens(manager, child);
  flight_update_tweens(manager, 0.25);
  CHECK(near(flight_get_node2d_x(child), END[0] * (double)flight_ease_out_exponential(0.25f)));

  void *finish = flight_create_stop_tween_options();
  CHECK(flight_set_stop_tween_options_complete(finish, true));
  flight_stop_node_2d_tweens(manager, child, y_key, 1, finish);
  flight_free_stop_tween_options(finish);
  CHECK(flight_get_node2d_y(child) == END[1]);
  CHECK(flight_get_node_2d_tween_progress(move_y) == 1.0f);
  CHECK(flight_get_node_2d_tween_progress(move_x) == 0.25f);
  flight_update_tweens(manager, 0.25);
  CHECK(near(flight_get_node2d_x(child), END[0] * (double)flight_ease_out_exponential(0.5f)));
  flight_stop_node_2d_tweens(manager, child, NULL, 0, NULL);
  flight_update_tweens(manager, 0.5);
  CHECK(near(flight_get_node2d_x(child), END[0] * (double)flight_ease_out_exponential(0.5f)));
  CHECK(!flight_has_node_2d_tweens_of(manager, child));
  flight_free_node_2d_tween(move_y);
  flight_free_node_2d_tween(move_x);

  /* NULL tween handles are ignored. */
  flight_seek_node_2d_tween(NULL, 0.5);
  flight_complete_node_2d_tween(NULL);
  flight_stop_node_2d_tween(NULL, NULL);
  CHECK(flight_get_node_2d_tween_progress(NULL) == 0.0f);

  flight_free_node_2d_tween(again);
  flight_free_node_2d_tween(tween);
  flight_free_node(solid);
  flight_free_node(child);
  flight_free_node(parent);
  flight_free_tween_manager(manager);
  printf("flight-ffi node 2d tween: ok\n");
  return 0;
}
