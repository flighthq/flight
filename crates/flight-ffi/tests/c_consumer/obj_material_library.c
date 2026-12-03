/* Parse an owned OBJ material library, borrow one material mutably, and exercise its generated
 * field accessors. The material pointer is never freed: the library remains its sole owner and is
 * released exactly once after the borrowed pointer's last use. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(bool ok, const char *what) {
  if (!ok) {
    printf("flight-ffi OBJ material library: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  void *library = flight_parse_obj_material_library(
      "newmtl painted\nNs 8\nKd 0.2 0.4 0.6\n", NULL);
  ok &= check(library != NULL && flight_get_obj_material_library_length(library) == 1,
              "parse one caller-owned material library");

  ok &= check(flight_get_obj_material_library_material_mut(NULL, 0) == NULL &&
                  flight_get_obj_material_library_material_mut(library, 1) == NULL,
              "refuse NULL and out-of-range mutable borrows");

  /* Take the live borrow only after every refusal probe. Calling either material accessor again
   * ends this mutable lend, so no re-lending occurs until its last write and read are complete. */
  void *material = flight_get_obj_material_library_material_mut(library, 0);
  ok &= check(material != NULL, "borrow its material mutably");
  ok &= check(flight_set_obj_material_anisotropy(material, 0.75f) &&
                  flight_has_obj_material_anisotropy(material),
              "set an optional scalar through the mutable borrow");
  float anisotropy = 0.0f;
  ok &= check(flight_get_obj_material_anisotropy(material, &anisotropy) && anisotropy == 0.75f,
              "read the optional scalar through the same borrow");
  ok &= check(flight_clear_obj_material_anisotropy(material) &&
                  !flight_has_obj_material_anisotropy(material),
              "clear the optional scalar");

  char name[] = "renamed";
  ok &= check(flight_set_obj_material_name(material, name), "replace its owned name");
  name[0] = 'X';
  char *read_name = flight_get_obj_material_name(
      flight_get_obj_material_library_material(library, 0));
  ok &= check(read_name != NULL && strcmp(read_name, "renamed") == 0,
              "the library owns a copy of the new name");
  flight_free_string(read_name);

  /* material is borrowed and has no matching free. The library releases it exactly once. */
  flight_free_obj_material_library(library);
  library = NULL;
  material = NULL;
  flight_free_obj_material_library(NULL);

  if (ok) {
    puts("flight-ffi OBJ material library: ok");
  }
  return ok ? 0 : 1;
}
