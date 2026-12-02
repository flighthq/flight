/* Strict C use of the shared asset descriptor. Its one C representation is the shared handle the
 * producer returns: the accessors lock it, its text is copied in and out, and one free releases
 * the handle. NULL or invalid UTF-8 fields are refused. */

#include <stdbool.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi asset descriptor: FAILED %s\n", what);
  }
  return ok;
}

static bool text_is(char *text, const char *expected) {
  bool ok = text != NULL && strcmp(text, expected) == 0;
  flight_free_string(text);
  return ok;
}

int main(void) {
  int ok = 1;
  char id[] = "hero";
  const char *groups[] = {"level", "boot"};
  void *descriptor = flight_create_asset_descriptor(id, "hero.png", "image", groups, 2);
  id[0] = 'X';
  ok &= check(descriptor != NULL && text_is(flight_get_asset_descriptor_id(descriptor), "hero"),
              "the id is copied into the shared descriptor");
  ok &= check(text_is(flight_get_asset_descriptor_url(descriptor), "hero.png"), "url");
  ok &= check(flight_set_asset_descriptor_url(descriptor, "hero@2x.png") &&
                  text_is(flight_get_asset_descriptor_url(descriptor), "hero@2x.png"),
              "the url is rewritten through the shared handle");
  ok &= check(!flight_set_asset_descriptor_url(descriptor, NULL) &&
                  text_is(flight_get_asset_descriptor_url(descriptor), "hero@2x.png"),
              "a NULL url changes nothing");
  flight_free_asset_descriptor_ref(descriptor);
  flight_free_asset_descriptor_ref(NULL);

  ok &= check(flight_create_asset_descriptor(NULL, "a", "image", NULL, 0) == NULL &&
                  flight_create_asset_descriptor("a", "\xff", "image", NULL, 0) == NULL &&
                  flight_create_asset_descriptor("a", "b", NULL, NULL, 0) == NULL,
              "NULL and invalid UTF-8 fields are refused");

  if (ok) {
    printf("flight-ffi asset descriptor: ok\n");
  }
  return ok ? 0 : 1;
}
