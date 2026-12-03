/* Strict-C proof for the shared Camera2D and SelectionState handles a gizmo retains. The gizmo
 * options share the caller's camera, overlay scene and selection; the caller releases its handles
 * before the gizmo (camera through the original free name, selection through the _ref free) and
 * the gizmo keeps updating. A selection slot re-enters the selection while it emits. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

struct ReentryProbe {
  void *state;
  FlightNode *node;
  int calls;
  size_t last_count;
  bool last_selected;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi gizmo camera identity: FAILED %s\n", what);
    failures += 1;
  }
}

/* Reads the selection that is emitting: the emitting call holds only a read lock on the shared
 * handle, so these reads must not block. */
static void on_selection_change(void *ctx, const FlightSignalPayloadRef *payload) {
  struct ReentryProbe *probe = ctx;
  check(payload != NULL, "selection change carries a payload token");
  probe->last_count = flight_get_selection_count(probe->state);
  probe->last_selected = flight_is_node_selected(probe->state, probe->node);
  probe->calls += 1;
}

static void release_probe(void *ctx) {
  struct ReentryProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  void *camera = flight_create_camera_2d();
  void *scene = flight_create_scene2d();
  void *selection = flight_create_selection_state();
  void *features = flight_create_node2d_gizmo_features();
  FlightNode *node = flight_create_display_object();
  check(camera != NULL && scene != NULL && selection != NULL && features != NULL && node != NULL,
        "create the gizmo's shared inputs");

  void *owner = flight_get_selection_signals(selection);
  void *change = flight_retain_selection_signals_on_change(owner);
  flight_free_selection_signals(owner);
  struct ReentryProbe probe = {selection, node, 0, 0, false, 0};
  void *connection = flight_connect_vec_node_ref_signal(change, on_selection_change, &probe,
                                                         release_probe, 0, false, NULL);
  check(connection != NULL, "connect the re-entering selection slot");

  flight_add_node_to_selection(selection, node);
  check(probe.calls == 1 && probe.last_count == 1 && probe.last_selected,
        "a slot reads the selection while it emits");

  /* Required fields in declaration order: camera, features, overlay scene, selection, viewport
   * height, viewport width. */
  void *options = flight_create_gizmo_create_options(camera, features, scene, selection, 600.0,
                                                     800.0);
  void *gizmo = flight_create_gizmo_state(options);
  check(options != NULL && gizmo != NULL, "create the gizmo from shared options");
  flight_update_gizmo(gizmo);

  check(flight_set_camera2_d_x(camera, 50.0) == 50.0, "move the caller's camera");
  flight_update_gizmo(gizmo);

  /* The caller releases every handle it shares before the gizmo is done with them. */
  flight_free_gizmo_create_options(options);
  flight_free_camera2_d(camera);
  flight_update_gizmo(gizmo);

  flight_remove_node_from_selection(selection, node);
  check(probe.calls == 2 && probe.last_count == 0 && !probe.last_selected,
        "a removal re-enters the selection too");
  flight_free_selection_state_ref(selection);
  flight_update_gizmo(gizmo);

  flight_dispose_gizmo_state(gizmo);
  flight_free_gizmo_state(gizmo);

  flight_disconnect_signal_connection(connection);
  check(probe.releases == 1, "disconnect releases the slot context once");
  flight_free_signal_connection(connection);
  flight_free_vec_node_ref_signal(change);
  flight_free_gizmo_node2_dfeatures(features);
  flight_free_node(node);
  flight_free_scene2_d_ref(scene);

  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi gizmo camera identity: ok\n");
  return 0;
}
