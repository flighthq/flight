/* A consumer-supplied Draco decoder is retained by a registry, while its decoded mesh owns copies
 * of the C attribute and index arrays. This fixture pins NULL refusal, clone-sensitive callback
 * teardown, and ArrayBufferView byte access under strict C and the sanitizers. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

struct DracoProbe {
  void *mesh;
  int calls;
  int releases;
};

static int failures = 0;

static void check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi gltf draco decoder: FAILED %s\n", what);
    failures += 1;
  }
}

static void *decode_draco(void *ctx, void *bytes, void *attribute_ids) {
  struct DracoProbe *probe = ctx;
  uint8_t payload[3] = {0};
  double position = -1.0;
  probe->calls += 1;
  check(flight_read_array_buffer_view_bytes(bytes, 0, payload, 3) == 3,
        "callback can read its borrowed payload");
  check(memcmp(payload, (uint8_t[]){9, 8, 7}, 3) == 0,
        "callback sees the exact payload slice");
  check(flight_get_gltf_draco_attribute_id(attribute_ids, "POSITION", &position),
        "callback can read the attribute map");
  check(position == 0.0, "callback sees the authored attribute id");
  return flight_clone_gltf_draco_mesh_ref(probe->mesh);
}

static void release_draco(void *ctx) {
  struct DracoProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  const float positions[] = {0.0f, 0.0f, 0.0f, 1.0f, 0.0f,
                             0.0f, 0.0f, 1.0f, 0.0f};
  const uint32_t indices[] = {0, 1, 2};
  const uint8_t framed[] = {0xa5, 9, 8, 7, 0xee};
  uint8_t copied[3] = {0};
  struct DracoProbe probe = {0};

  void *mesh = flight_create_gltf_draco_mesh_ref();
  check(mesh != NULL, "create decoded mesh carrier");
  check(flight_set_gltf_draco_mesh_attribute(
            mesh, "POSITION", (void *)positions,
            sizeof(positions) / sizeof(positions[0])),
        "copy decoded POSITION values");
  check(flight_set_gltf_draco_mesh_indices(
            mesh, (void *)indices, sizeof(indices) / sizeof(indices[0])),
        "copy decoded triangle indices");
  check(flight_set_gltf_draco_mesh_vertex_count_ref(mesh, 3),
        "set decoded vertex count");
  probe.mesh = mesh;

  void *view = flight_create_array_buffer_view_from_bytes((void *)framed, sizeof(framed));
  check(view != NULL, "create payload view");
  check(flight_read_array_buffer_view_bytes(view, 1, copied, 3) == 3,
        "copy a view-relative payload range");
  check(memcmp(copied, (uint8_t[]){9, 8, 7}, 3) == 0,
        "view-relative copy uses the exact bytes");

  void *registry = flight_create_gltf_draco_registry();
  check(registry != NULL, "create decoder registry");
  flight_register_gltf_draco_decoder(registry, NULL, &probe, release_draco);
  check(!flight_has_gltf_draco_decoder(registry),
        "NULL callback leaves the registry empty");
  check(probe.releases == 0, "NULL callback retains no context");

  flight_register_gltf_draco_decoder(registry, decode_draco, &probe, release_draco);
  check(flight_has_gltf_draco_decoder(registry), "register retained decoder callback");
  void *decoder = flight_get_gltf_draco_decoder(registry);
  check(decoder != NULL, "get an independent decoder clone");
  flight_unregister_gltf_draco_decoder(registry);
  check(probe.releases == 0, "decoder clone keeps callback context alive");
  flight_free_gltf_draco_decoder(decoder);
  check(probe.releases == 1, "last decoder clone releases context once");

  flight_free_gltf_draco_registry(registry);
  flight_free_array_buffer_view(view);
  flight_free_gltf_draco_mesh_ref(mesh);
  check(probe.releases == 1, "later teardown does not release twice");

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi gltf draco decoder: ok");
  return 0;
}
