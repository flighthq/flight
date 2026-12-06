/* The GUI generic controller family from C, over its one C instantiation: a runtime with no
 * application fields (GuiControllerRuntime<()>) shared by GuiController<()> handles, acting on 2D
 * nodes. Create and dispose; position, scale, visibility and the visual properties written through
 * the runtime and read back from the node; a hit area held until disposal; pointer, keyboard and
 * focus interactions and a button's click signal connected through the runtime, delivered by the
 * SDK's GUI emitters, and released exactly once on disposal. Invalid and wrong-kind inputs are
 * refused without effect. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi gui controller: FAILED %s\n", what);
    failures += 1;
  }
}

/* GuiOrientation, NodeInteractiveStateProperty, InteractionSignalName and HitArea discriminants, in
 * declaration order. */
enum { HORIZONTAL, VERTICAL };
enum { ALPHA, SCALE_X, SCALE_Y, VISIBLE, X, Y };
enum { ON_CLICK = 0, ON_FOCUS_IN = 3, ON_FOCUS_OUT = 4, ON_KEY_DOWN = 5, ON_POINTER_DOWN = 9 };
enum { HIT_AREA_NODE = 3 };

struct probe {
  int calls;
  int events;
  int releases;
};

static void receive(void *context) {
  ((struct probe *)context)->calls += 1;
}

static void receive_event(void *context, void *event) {
  struct probe *probe = context;
  probe->calls += 1;
  probe->events += event != NULL;
}

static void release_probe(void *context) {
  ((struct probe *)context)->releases += 1;
}

static void count_clear(void *context) {
  *(int *)context += 1;
}

static bool near(double actual, double expected) {
  return actual > expected - 1e-6 && actual < expected + 1e-6;
}

static int hit_area_variant(FlightNode *node) {
  void *hit_area = flight_get_node_hit_area(node);
  int variant = flight_get_hit_area_variant(hit_area);
  flight_free_hit_area(hit_area);
  return variant;
}

int main(void) {
  FlightGuiControllerRuntime *runtime = flight_create_gui_controller_runtime();
  check(runtime != NULL, "a runtime is created");
  FlightGuiController *controller = flight_create_gui_controller(runtime);
  check(controller != NULL, "a controller shares the runtime");
  check(flight_create_gui_controller(NULL) == NULL, "a NULL runtime makes no controller");

  /* Position, scale and visibility through the runtime, read back from the node. */
  FlightNode *target = flight_create_display_object();
  flight_set_gui_position(runtime, target, HORIZONTAL, 30.0);
  flight_set_gui_position(runtime, target, VERTICAL, 40.0);
  check(near(flight_get_node2d_x(target), 30.0) && near(flight_get_node2d_y(target), 40.0),
        "position writes the selected axis");
  flight_set_gui_scale(runtime, target, HORIZONTAL, 3.0);
  flight_set_gui_scale(runtime, target, VERTICAL, 2.0);
  check(near(flight_get_node2d_scale_x(target), 3.0) &&
            near(flight_get_node2d_scale_y(target), 2.0),
        "scale writes the selected axis");
  flight_set_gui_visible(runtime, target, false);
  check(!flight_get_node2d_visible(target), "visibility hides the node");
  flight_set_gui_visible(runtime, target, true);
  check(flight_get_node2d_visible(target), "visibility shows the node");

  flight_set_gui_visual_property(runtime, target, ALPHA, 0.5, true);
  flight_set_gui_visual_property(runtime, target, X, 11.0, true);
  flight_set_gui_visual_property(runtime, target, Y, 12.0, true);
  flight_set_gui_visual_property(runtime, target, SCALE_X, 1.5, true);
  flight_set_gui_visual_property(runtime, target, SCALE_Y, 2.5, true);
  check(near(flight_get_node2d_alpha(target), 0.5) && near(flight_get_node2d_x(target), 11.0) &&
            near(flight_get_node2d_y(target), 12.0) &&
            near(flight_get_node2d_scale_x(target), 1.5) &&
            near(flight_get_node2d_scale_y(target), 2.5),
        "numeric visual properties read the number argument");
  flight_set_gui_visual_property(runtime, target, VISIBLE, 99.0, false);
  check(!flight_get_node2d_visible(target) && near(flight_get_node2d_x(target), 11.0),
        "the visible property reads the boolean argument only");
  flight_set_gui_visible(runtime, target, true);

  /* Invalid and wrong-kind inputs change nothing. */
  flight_set_gui_position(runtime, target, 2, 60.0);
  flight_set_gui_scale(runtime, target, UINT32_MAX, 60.0);
  flight_set_gui_visual_property(runtime, target, 6, 60.0, false);
  check(near(flight_get_node2d_x(target), 11.0) && near(flight_get_node2d_y(target), 12.0) &&
            near(flight_get_node2d_scale_x(target), 1.5) && flight_get_node2d_visible(target),
        "an orientation or property that names no variant does nothing");
  flight_set_gui_position(NULL, target, HORIZONTAL, 60.0);
  flight_set_gui_visible(NULL, target, false);
  flight_set_gui_position(runtime, NULL, HORIZONTAL, 60.0);
  check(near(flight_get_node2d_x(target), 11.0) && flight_get_node2d_visible(target),
        "a NULL runtime or node does nothing");
  FlightNode *node3d = flight_create_node3d("not-2d");
  check(node3d != NULL, "a 3D node is created");
  flight_set_gui_position(runtime, node3d, HORIZONTAL, 60.0);
  flight_set_gui_visible(runtime, node3d, false);
  flight_configure_gui_hit_area(runtime, node3d, target);

  /* A hit area configured through the runtime holds until disposal. */
  FlightNode *hit_area = flight_create_display_object();
  check(hit_area_variant(target) == -1, "the target starts without a hit area");
  flight_configure_gui_hit_area(runtime, target, hit_area);
  check(hit_area_variant(target) == HIT_AREA_NODE, "the hit area is the configured node");
  void *configured = flight_get_node_hit_area(target);
  FlightNode *configured_node = flight_get_hit_area_node(configured);
  check(configured_node != NULL && flight_node_equals(configured_node, hit_area),
        "the hit area names the configured node");
  flight_free_node(configured_node);
  flight_free_hit_area(configured);
  flight_configure_gui_hit_area(runtime, target, node3d);
  check(hit_area_variant(target) == HIT_AREA_NODE, "a wrong-kind hit area is refused");

  /* Interactions and a button click signal connect through the runtime. */
  void *options = flight_create_button_controller_options(target);
  void *button = flight_create_button_controller(options);
  flight_free_button_controller_options(options);
  void *signals = flight_get_button_controller_signals(button);
  FlightGuiUnitSignal *click = flight_get_button_controller_click_signal(signals);
  flight_free_button_controller_signals_ref(signals);
  check(click != NULL, "the button lends its click signal");

  struct probe pointer = {0};
  struct probe keyboard = {0};
  struct probe focus = {0};
  struct probe clicked = {0};
  struct probe refused = {0};
  check(!flight_connect_gui_pointer_interaction(runtime, target, ON_FOCUS_IN, receive_event,
                                                &refused, release_probe),
        "a pointer connection refuses a focus signal");
  check(!flight_connect_gui_keyboard_interaction(runtime, target, ON_CLICK, receive_event,
                                                 &refused, release_probe),
        "a keyboard connection refuses a pointer signal");
  check(!flight_connect_gui_focus_interaction(runtime, node3d, ON_FOCUS_IN, receive_event,
                                              &refused, release_probe),
        "an interaction refuses a node that is not 2D");
  check(!flight_connect_gui_pointer_interaction(runtime, target, ON_CLICK, NULL, &refused,
                                                release_probe),
        "an interaction refuses a NULL callback");
  check(!flight_connect_gui_signal(NULL, click, receive, &refused, release_probe),
        "a signal refuses a NULL runtime");
  check(refused.releases == 0, "a refused connection keeps its context with the caller");

  check(flight_connect_gui_pointer_interaction(runtime, target, ON_POINTER_DOWN, receive_event,
                                               &pointer, release_probe),
        "a pointer interaction connects");
  check(flight_connect_gui_keyboard_interaction(runtime, target, ON_KEY_DOWN, receive_event,
                                                &keyboard, release_probe),
        "a keyboard interaction connects");
  check(flight_connect_gui_focus_interaction(runtime, target, ON_FOCUS_OUT, receive_event,
                                             &focus, release_probe),
        "a focus interaction connects");
  check(flight_connect_gui_signal(runtime, click, receive, &clicked, release_probe),
        "the click signal connects");

  flight_emit_gui_pointer(target, ON_POINTER_DOWN, NULL);
  flight_emit_gui_keyboard(target, ON_KEY_DOWN, "Enter");
  check(pointer.calls == 1 && pointer.events == 1, "a pointer event reaches its connection");
  check(keyboard.calls == 1 && keyboard.events == 1, "a keyboard event reaches its connection");
  flight_emit_gui_pointer(target, ON_CLICK, NULL);
  check(clicked.calls == 1 && pointer.calls == 1, "a click reaches the button's click signal");
  check(pointer.releases + keyboard.releases + focus.releases + clicked.releases == 0,
        "connected contexts stay retained until disposal");

  /* Disposal runs cleanups once, releases every context once and ends delivery. */
  int clears = 0;
  flight_dispose_gui_controller(controller, count_clear, &clears);
  flight_dispose_gui_controller(controller, count_clear, &clears);
  flight_dispose_gui_controller(NULL, count_clear, &clears);
  check(clears == 1, "disposal runs the clear callback once");
  check(pointer.releases == 1 && keyboard.releases == 1 && focus.releases == 1 &&
            clicked.releases == 1,
        "disposal releases each connected context once");
  check(hit_area_variant(target) == -1, "disposal clears the configured hit area");
  flight_emit_gui_pointer(target, ON_POINTER_DOWN, NULL);
  flight_emit_gui_pointer(target, ON_CLICK, NULL);
  check(pointer.calls == 1 && clicked.calls == 1, "nothing is delivered after disposal");
  struct probe late = {0};
  check(!flight_connect_gui_signal(runtime, click, receive, &late, release_probe) &&
            late.releases == 0,
        "a disposed runtime refuses a connection and keeps the context with the caller");
  flight_set_gui_position(runtime, target, HORIZONTAL, 70.0);
  check(near(flight_get_node2d_x(target), 11.0), "a disposed runtime writes nothing");

  flight_free_gui_unit_signal(click);
  flight_dispose_button_controller(button);
  flight_free_button_controller(button);
  flight_free_gui_controller(controller);
  flight_free_gui_controller_runtime(runtime);
  flight_free_node(node3d);
  flight_free_node(hit_area);
  flight_free_node(target);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi gui controller: ok\n");
  return 0;
}
