// A C caller builds each share content alternative and a file descriptor, and asks the core
// checks whether they carry anything to share. No host share capability is involved.

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

static bool check(bool condition, const char *message) {
  if (!condition) {
    fprintf(stderr, "share records: %s\n", message);
  }
  return condition;
}

static bool check_content(void) {
  bool ok = true;
  void *text = flight_create_share_text_content("hello");
  void *title = flight_create_share_title_content("");
  void *url = flight_create_share_url_content("https://example.invalid/");
  ok &= check(text != NULL && title != NULL && url != NULL &&
                  flight_create_share_text_content(NULL) == NULL,
              "each alternative is built from its required field; NULL builds none");
  ok &= check(!flight_has_share_text_content_title(text) && !flight_has_share_url_content_text(url),
              "optional fields start absent");

  void *text_content = flight_create_share_content_from_text(text);
  void *title_content = flight_create_share_content_from_title(title);
  void *url_content = flight_create_share_content_from_url(url);
  ok &= check(flight_has_share_content_fields(text_content) &&
                  flight_has_share_content_fields(url_content),
              "nonempty text or url is shareable content");
  ok &= check(!flight_has_share_content_fields(title_content),
              "an empty title alone carries nothing to share");
  flight_free_share_content(title_content);

  flight_set_share_title_content_url(title, "https://example.invalid/page");
  title_content = flight_create_share_content_from_title(title);
  ok &= check(flight_has_share_content_fields(title_content),
              "an optional url set through its accessor makes the content shareable");
  char *read_back = flight_get_share_title_content_url(title);
  ok &= check(read_back != NULL && strcmp(read_back, "https://example.invalid/page") == 0,
              "the optional field reads back");
  flight_free_string(read_back);

  flight_free_share_content(text_content);
  flight_free_share_content(title_content);
  flight_free_share_content(url_content);
  flight_free_share_text_content(text);
  flight_free_share_title_content(title);
  flight_free_share_url_content(url);
  return ok;
}

static bool check_files(void) {
  bool ok = true;
  void *file = flight_create_share_file("note.txt", "text/plain", "data:text/plain;base64,aGk=");
  ok &= check(file != NULL && flight_is_share_file_valid(file), "a data-url file is valid");
  void *bare = flight_create_share_file("note.txt", "text/plain", "https://example.invalid/note");
  ok &= check(bare != NULL && !flight_is_share_file_valid(bare), "a non-data url is not");
  void *unnamed = flight_create_share_file("", "text/plain", "data:text/plain,hi");
  ok &= check(unnamed != NULL && !flight_is_share_file_valid(unnamed), "an unnamed file is not");
  ok &= check(flight_create_share_file("note.txt", NULL, "data:,") == NULL,
              "a NULL field builds no file");
  char *mime = flight_get_share_file_mime_type(file);
  ok &= check(mime != NULL && strcmp(mime, "text/plain") == 0, "the file keeps its MIME type");
  flight_free_string(mime);
  flight_free_share_file(unnamed);
  flight_free_share_file(bare);
  flight_free_share_file(file);
  return ok;
}

int main(void) {
  bool ok = check_content();
  ok &= check_files();
  if (!ok) {
    return 1;
  }
  printf("flight-ffi share records: ok\n");
  return 0;
}
