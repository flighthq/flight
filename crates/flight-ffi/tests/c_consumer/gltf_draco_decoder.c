/* A valid glTF JSON fixture carries a KHR_draco_mesh_compression primitive whose payload is decoded
 * by the consumer callback. This pins dispatch through parseGltf, the resulting real mesh geometry,
 * NULL refusal, clone-sensitive callback teardown, and byte/attribute-map access under strict C. */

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
  bool saw_payload;
  bool saw_attribute_ids;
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
  double normal = -1.0;
  probe->calls += 1;
  probe->saw_payload =
      flight_read_array_buffer_view_bytes(bytes, 0, payload, 3) == 3 &&
      memcmp(payload, (uint8_t[]){9, 8, 7}, 3) == 0;
  probe->saw_attribute_ids =
      flight_get_gltf_draco_attribute_id_count(attribute_ids) == 2 &&
      flight_get_gltf_draco_attribute_id(attribute_ids, "POSITION", &position) &&
      flight_get_gltf_draco_attribute_id(attribute_ids, "NORMAL", &normal) &&
      position == 0.0 && normal == 1.0;
  return flight_clone_gltf_draco_mesh_ref(probe->mesh);
}

static void release_draco(void *ctx) {
  struct DracoProbe *probe = ctx;
  probe->releases += 1;
}

int main(void) {
  const float positions[] = {0.0f, 0.0f, 0.0f, 1.0f, 0.0f,
                             0.0f, 0.0f, 1.0f, 0.0f};
  const float normals[] = {0.0f, 0.0f, 1.0f, 0.0f, 0.0f,
                           1.0f, 0.0f, 0.0f, 1.0f};
  const uint32_t indices[] = {0, 1, 2};
  const char *gltf =
      "{\"asset\":{\"version\":\"2.0\"},"
      "\"accessors\":["
      "{\"componentType\":5126,\"count\":3,\"type\":\"VEC3\"},"
      "{\"componentType\":5125,\"count\":3,\"type\":\"SCALAR\"},"
      "{\"componentType\":5126,\"count\":3,\"type\":\"VEC3\"}],"
      "\"bufferViews\":[{\"buffer\":0,\"byteLength\":3,\"byteOffset\":0}],"
      "\"buffers\":[{\"byteLength\":3,"
      "\"uri\":\"data:application/octet-stream;base64,CQgH\"}],"
      "\"extensionsUsed\":[\"KHR_draco_mesh_compression\"],"
      "\"meshes\":[{\"primitives\":[{"
      "\"attributes\":{\"NORMAL\":2,\"POSITION\":0},\"indices\":1,"
      "\"extensions\":{\"KHR_draco_mesh_compression\":{"
      "\"attributes\":{\"NORMAL\":1,\"POSITION\":0},\"bufferView\":0}}}]}],"
      "\"nodes\":[{\"mesh\":0}],\"scenes\":[{\"nodes\":[0]}],\"scene\":0}";
  struct DracoProbe probe = {0};

  void *mesh = flight_create_gltf_draco_mesh_ref();
  check(mesh != NULL, "create decoded mesh carrier");
  check(flight_set_gltf_draco_mesh_attribute(
            mesh, "POSITION", (void *)positions,
            sizeof(positions) / sizeof(positions[0])),
        "copy decoded POSITION values");
  check(flight_set_gltf_draco_mesh_attribute(
            mesh, "NORMAL", (void *)normals,
            sizeof(normals) / sizeof(normals[0])),
        "copy decoded NORMAL values");
  check(flight_set_gltf_draco_mesh_indices(
            mesh, (void *)indices, sizeof(indices) / sizeof(indices[0])),
        "copy decoded triangle indices");
  check(flight_set_gltf_draco_mesh_vertex_count_ref(mesh, 3),
        "set decoded vertex count");
  probe.mesh = mesh;

  void *registry = flight_create_gltf_draco_registry();
  check(registry != NULL, "create decoder registry");
  flight_register_gltf_draco_decoder(registry, NULL, &probe, release_draco);
  check(!flight_has_gltf_draco_decoder(registry),
        "NULL callback leaves the registry empty");
  check(probe.releases == 0, "NULL callback retains no context");

  flight_register_gltf_draco_decoder(registry, decode_draco, &probe, release_draco);
  check(flight_has_gltf_draco_decoder(registry), "register retained decoder callback");
  void *options = flight_create_gltf_import_options();
  check(options != NULL, "create glTF import options");
  check(!flight_set_gltf_import_options_draco_registry(NULL, registry) &&
            !flight_set_gltf_import_options_draco_registry(options, NULL),
        "registry attachment refuses NULL handles");
  check(flight_set_gltf_import_options_draco_registry(options, registry),
        "retain registered decoder in import options");
  flight_unregister_gltf_draco_decoder(registry);
  check(probe.releases == 0, "import options keep callback context alive");
  flight_free_gltf_draco_registry(registry);
  check(probe.releases == 0, "registry teardown leaves retained import decoder alive");

  void *document = flight_parse_gltf(gltf, NULL, options);
  check(document != NULL, "parse the real compressed glTF fixture");
  check(probe.calls == 1, "parse dispatches the registered decoder once");
  check(probe.saw_payload, "callback sees the fixture payload bytes");
  check(probe.saw_attribute_ids, "callback sees both extension attribute ids");
  check(flight_get_scene3_ddocument_mesh_count(document) == 1,
        "decoded primitive becomes one document mesh");
  check(flight_get_scene3_ddocument_mesh_vertex_count(document, 0) == 3 &&
            flight_get_scene3_ddocument_mesh_index_count(document, 0) == 3,
        "decoded arrays become real indexed geometry");
  void *position = flight_create_vector3(0.0, 0.0, 0.0);
  check(position != NULL &&
            flight_get_scene3_ddocument_mesh_vertex_position(position, document,
                                                              0, 1) &&
            flight_get_vector3_x(position) == 1.0,
        "decoded POSITION output survives geometry construction");
  check(flight_get_scene3_ddocument_mesh_vertex_count(document, 1) == 0 &&
            !flight_get_scene3_ddocument_mesh_vertex_position(position, document,
                                                              1, 0),
        "decoded mesh query refuses an out-of-range index");

  flight_free_vector3(position);
  flight_free_scene3_ddocument_ref(document);
  flight_free_gltf_draco_mesh_ref(mesh);
  check(probe.releases == 0, "decoded output does not own callback context");
  flight_free_gltf_import_options(options);
  check(probe.releases == 1, "last retained decoder releases context once");

  if (failures != 0) {
    return 1;
  }
  puts("flight-ffi gltf draco decoder: ok");
  return 0;
}
