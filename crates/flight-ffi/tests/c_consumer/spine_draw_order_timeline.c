/* The Spine JSON draw order timeline reader from C through the actual importer. The "shuffle"
 * animation authors three draw order keys over slots a, b and c:
 *
 *   t = 0  no offsets          draw positions a 0, b 1, c 2
 *   t = 1  a moves forward 2   a 2, b 0, c 1
 *   t = 2  c moves back 2      a 1, b 2, c 0
 *
 * An imported animation lends its draw order timeline, borrowed while the import is alive; C
 * samples it at several times by finding the step key and reading that key's row of draw
 * positions. An animation that authored no draw order, a NULL animation and an import without the
 * draw order reader lend NULL. Copying the arrays out keeps the order past the import. */

#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi spine draw order timeline: FAILED %s\n", what);
    failures += 1;
  }
}

static const char SPINE[] =
    "{\"skeleton\":{},\"bones\":[{\"name\":\"root\"}],"
    "\"slots\":[{\"name\":\"a\",\"bone\":\"root\"},{\"name\":\"b\",\"bone\":\"root\"},"
    "{\"name\":\"c\",\"bone\":\"root\"}],"
    "\"animations\":{\"still\":{},\"shuffle\":{\"drawOrder\":["
    "{\"time\":0},"
    "{\"time\":1,\"offsets\":[{\"slot\":\"a\",\"offset\":2}]},"
    "{\"time\":2,\"offsets\":[{\"slot\":\"c\",\"offset\":-2}]}]}}}";

enum { SLOTS = 3, KEYS = 3 };

struct draw_order {
  double times[KEYS];
  float orderings[KEYS * SLOTS];
};

static void *import(bool draw_order_reader) {
  void *registry = flight_create_spine_json_registry();
  FlightSpineJsonSectionHandler *sections[] = {flight_get_spine_json_bones_section_reader(),
                                               flight_get_spine_json_slots_section_reader(),
                                               flight_get_spine_json_animations_section_reader()};
  const char *kinds[] = {"bones", "slots", "animations"};
  for (size_t i = 0; i < 3; i += 1) {
    flight_register_spine_json_section_handler(registry, kinds[i], sections[i]);
    flight_free_spine_json_section_handler(sections[i]);
  }
  if (draw_order_reader) {
    FlightSpineJsonTimelineHandler *reader = flight_get_spine_json_draw_order_timeline_reader();
    flight_register_spine_json_timeline_handler(registry, "drawOrder", reader);
    flight_free_spine_json_timeline_handler(reader);
  }
  void *imported = flight_parse_spine_skeleton_with_registry(SPINE, registry, NULL);
  flight_free_spine_json_registry(registry);
  return imported;
}

static void *animation_named(void *imported, const char *name) {
  for (size_t i = 0; i < flight_get_skeleton2_dimport_animations_len(imported); i += 1) {
    void *animation = flight_get_skeleton2_dimport_animations_at(imported, i);
    char *found = flight_get_skeleton2_dimport_animation_name(animation);
    bool match = found != NULL && strcmp(found, name) == 0;
    flight_free_string(found);
    if (match) {
      return animation;
    }
  }
  return NULL;
}

/* Copies the lent timeline into a caller-owned record; false unless it has KEYS keys. */
static bool copy_draw_order(const void *timeline, struct draw_order *out) {
  float times[KEYS] = {0};
  size_t times_len = 0;
  size_t orderings_len = 0;
  bool ok = flight_get_skeleton2_ddraw_order_timeline_times((void *)timeline, times, KEYS,
                                                            &times_len) &&
            flight_get_skeleton2_ddraw_order_timeline_orderings(
                (void *)timeline, out->orderings, KEYS * SLOTS, &orderings_len) &&
            times_len == KEYS && orderings_len == KEYS * SLOTS;
  for (size_t i = 0; i < KEYS; i += 1) {
    out->times[i] = times[i];
  }
  return ok;
}

/* Whether the draw positions of slots a, b and c at time are the given ones. */
static bool positions_at(const struct draw_order *order, double time, int a, int b, int c) {
  int32_t key = flight_find_skeleton_2d_step_keyframe((void *)order->times, KEYS, time);
  if (key < 0) {
    return false;
  }
  const float *row = &order->orderings[key * SLOTS];
  return row[0] == (float)a && row[1] == (float)b && row[2] == (float)c;
}

int main(void) {
  void *imported = import(true);
  check(flight_get_skeleton2_dimport_animations_len(imported) == 2, "both animations import");
  void *shuffle = animation_named(imported, "shuffle");
  void *still = animation_named(imported, "still");
  const void *timeline = flight_get_skeleton2_dimport_animation_draw_order(shuffle);
  check(timeline != NULL, "the shuffle animation lends its draw order");
  check(flight_get_skeleton2_dimport_animation_draw_order(shuffle) == timeline,
        "the lent draw order is stable");
  check(flight_get_skeleton2_dimport_animation_draw_order(still) == NULL,
        "an animation that authored no draw order lends NULL");
  check(flight_get_skeleton2_dimport_animation_draw_order(NULL) == NULL,
        "a NULL animation lends NULL");

  struct draw_order order;
  check(copy_draw_order(timeline, &order), "the timeline has three keys over three slots");
  check(order.times[0] == 0.0 && order.times[1] == 1.0 && order.times[2] == 2.0,
        "the keys keep their authored times");
  flight_free_skeleton2_dimport(imported);

  /* The copied order outlives the import and differs at each authored key. */
  check(positions_at(&order, 0.5, 0, 1, 2), "before the first move the slots keep setup order");
  check(positions_at(&order, 1.0, 2, 0, 1) && positions_at(&order, 1.5, 2, 0, 1),
        "after the first key a draws last");
  check(positions_at(&order, 2.5, 1, 2, 0), "after the second key c draws first");
  check(positions_at(&order, -1.0, 0, 1, 2), "before the first key the first key's order holds");

  /* Without the draw order reader the animation authors no timeline. */
  imported = import(false);
  check(flight_get_skeleton2_dimport_animation_draw_order(animation_named(imported, "shuffle")) ==
            NULL,
        "an unregistered draw order reader leaves no timeline");
  flight_free_skeleton2_dimport(imported);
  if (failures != 0) {
    return 1;
  }
  printf("flight-ffi spine draw order timeline: ok\n");
  return 0;
}
