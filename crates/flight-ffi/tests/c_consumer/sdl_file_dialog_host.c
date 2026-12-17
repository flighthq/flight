/* Strict C reading of a FileDialogHandle a real host issued. The SDL service host runs its
 * open-file dialog (here SDL's zenity driver, whose process stands in for the user's choice), and C
 * receives the owned FileOpenDialogResult through the completion. C reads the result's variant, an
 * owned copy of its selection and an owned clone of the selected handle; each outlives the value it
 * was read from and is released once by its own free. The handle is the host's: it names the chosen
 * file and its absolute path. Its retained readers can read that file outside the storage root.
 * A save dialog's single handle is also available through its selection. */

#include <stdbool.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <threads.h>

#include "flight_ffi.h"

#define CHECK(condition)                                                                     \
  do {                                                                                       \
    if (!(condition)) {                                                                      \
      fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition);                 \
      return 1;                                                                              \
    }                                                                                        \
  } while (0)

struct pointer_result {
  atomic_uint calls;
  void *value;
  char *error;
};

static void complete_pointer(void *context, void *value, char *error) {
  struct pointer_result *result = context;
  result->value = value;
  result->error = error;
  atomic_fetch_add_explicit(&result->calls, 1, memory_order_release);
}

static void complete_text(void *context, char *value, char *error) {
  complete_pointer(context, value, error);
}

static int pump_until(FlightSdlServiceHost *host, const atomic_uint *calls) {
  for (int attempt = 0; attempt < 1000 &&
                        atomic_load_explicit(calls, memory_order_acquire) == 0;
       attempt++) {
    flight_pump_sdl_service_host(host);
    thrd_sleep(&(struct timespec){.tv_nsec = 10 * 1000 * 1000}, NULL);
  }
  return atomic_load_explicit(calls, memory_order_acquire) == 1 ? 0 : 1;
}

int main(int argc, char **argv) {
  CHECK(argc == 3);
  const char *picked = argv[2];
  FlightSdlServiceHost *host = flight_create_sdl_service_host(argv[1], "strict-c-dialog");
  CHECK(host != NULL);
  void *open_dialog = flight_get_sdl_service_host_file_open_dialog(host);
  void *options = flight_create_open_file_dialog_options();
  CHECK(open_dialog != NULL && options != NULL);

  CHECK(flight_set_open_file_dialog_options_title(options, "Read files"));
  CHECK(flight_set_open_file_dialog_options_starting_directory(options, argv[1]));
  struct pointer_result shown = {0};
  flight_show_open_file_dialog(open_dialog, options, complete_pointer, &shown);
  CHECK(pump_until(host, &shown.calls) == 0);
  CHECK(shown.error == NULL && shown.value != NULL);
  void *result = shown.value;
  CHECK(flight_get_file_open_dialog_result_variant(result) == 0);

  void *selection = flight_get_file_open_dialog_result_selected(result);
  CHECK(selection != NULL);
  /* The selection and handle are copies: they outlive the result they were read from. */
  flight_free_file_open_dialog_result(result);
  CHECK(flight_get_file_dialog_selection_handles_len(selection) == 1);
  CHECK(flight_get_file_dialog_selection_handles_at(selection, 1) == NULL);
  void *handle = flight_get_file_dialog_selection_handles_at(selection, 0);
  flight_free_file_dialog_selection(selection);
  CHECK(handle != NULL);
  char *path = flight_get_file_dialog_handle_path(handle);
  char *name = flight_get_file_dialog_handle_name(handle);
  CHECK(path != NULL && strcmp(path, picked) == 0);
  const char *slash = strrchr(picked, '/');
  CHECK(name != NULL && slash != NULL && strcmp(name, slash + 1) == 0);
  flight_free_string(name);
  flight_free_string(path);

  const void *file_system = flight_get_sdl_service_host_file_system(host);
  CHECK(file_system != NULL);
  /* Replace the selection's path after the provider has acquired the chosen file. */
  CHECK(remove(picked) == 0);
  FILE *replacement = fopen(picked, "wb");
  CHECK(replacement != NULL);
  CHECK(fputs("replacement", replacement) >= 0);
  CHECK(fclose(replacement) == 0);

  const char expected[] = "chosen through the host";
  struct pointer_result text = {0};
  flight_read_dialog_handle_text_file(file_system, handle, NULL, complete_text, &text);
  CHECK(pump_until(host, &text.calls) == 0);
  CHECK(text.error == NULL && text.value != NULL && strcmp(text.value, expected) == 0);
  flight_free_string(text.value);

  struct pointer_result binary = {0};
  flight_read_dialog_handle_binary_file(file_system, handle, NULL, complete_pointer, &binary);
  CHECK(pump_until(host, &binary.calls) == 0);
  CHECK(binary.error == NULL && binary.value != NULL);
  CHECK(flight_read_dialog_handle_binary_file_result_len(binary.value) == sizeof(expected) - 1);
  const uint8_t *bytes = flight_read_dialog_handle_binary_file_result_get(binary.value, 0);
  CHECK(bytes != NULL && memcmp(bytes, expected, sizeof(expected) - 1) == 0);
  flight_read_dialog_handle_binary_file_result_free(binary.value);

  struct pointer_result direct = {0};
  flight_read_text_file(file_system, picked, NULL, complete_text, &direct);
  CHECK(pump_until(host, &direct.calls) == 0);
  CHECK(direct.error != NULL && direct.value == NULL);
  flight_free_string(direct.error);

  flight_free_file_dialog_handle_ref(handle);
  {
    CHECK(flight_request_open_file_dialog(NULL, options) == NULL);
    CHECK(flight_poll_open_file_dialog(NULL) == -1);
    void *request = flight_request_open_file_dialog(open_dialog, options);
    CHECK(request != NULL);
    CHECK(flight_take_open_file_dialog_result(request) == NULL);
    for (int i = 0; i < 1000 && flight_poll_open_file_dialog(request) == 0; ++i) {
      flight_pump_sdl_service_host(host);
      thrd_sleep(&(struct timespec){.tv_nsec = 10 * 1000 * 1000}, NULL);
    }
    CHECK(flight_poll_open_file_dialog(request) == 1);
    CHECK(flight_take_open_file_dialog_error(request) == NULL);
    void *answer = flight_take_open_file_dialog_result(request);
    CHECK(answer && flight_get_file_open_dialog_result_variant(answer) == 0);
    CHECK(flight_poll_open_file_dialog(request) == 3);
    CHECK(flight_take_open_file_dialog_result(request) == NULL);
    flight_free_open_file_dialog_request(request);
    flight_free_file_open_dialog_result(answer);
  }
  flight_free_open_file_dialog_options(options);

  /* A save dialog's single handle reads the same way, through its handle selection. */
  void *save_dialog = flight_get_sdl_service_host_file_save_dialog(host);
  void *save_options = flight_create_save_file_dialog_options();
  CHECK(save_dialog != NULL && save_options != NULL);
  CHECK(flight_set_save_file_dialog_options_title(save_options, "Write file"));
  CHECK(flight_set_save_file_dialog_options_starting_directory(save_options, argv[1]));
  CHECK(flight_set_save_file_dialog_options_default_name(save_options, "new file.txt"));
  struct pointer_result saved = {0};
  flight_show_save_file_dialog(save_dialog, save_options, complete_pointer, &saved);
  CHECK(pump_until(host, &saved.calls) == 0);
  CHECK(saved.error == NULL && saved.value != NULL);
  CHECK(flight_get_file_save_dialog_result_variant(saved.value) == 0);
  CHECK(flight_get_file_open_dialog_result_variant(NULL) == -1);
  void *save_selection = flight_get_file_save_dialog_result_selected(saved.value);
  flight_free_file_save_dialog_result(saved.value);
  CHECK(save_selection != NULL);
  void *save_handle = flight_get_file_dialog_handle_selection_handle(save_selection);
  flight_free_file_dialog_handle_selection(save_selection);
  CHECK(save_handle != NULL);
  char *save_path = flight_get_file_dialog_handle_path(save_handle);
  CHECK(save_path != NULL && strcmp(save_path, picked) == 0);
  flight_free_string(save_path);
  flight_free_file_dialog_handle_ref(save_handle);
  {
    CHECK(flight_request_save_file_dialog(NULL, save_options) == NULL);
    CHECK(flight_poll_save_file_dialog(NULL) == -1);
    void *request = flight_request_save_file_dialog(save_dialog, save_options);
    CHECK(request != NULL);
    CHECK(flight_take_save_file_dialog_result(request) == NULL);
    for (int i = 0; i < 1000 && flight_poll_save_file_dialog(request) == 0; ++i) {
      flight_pump_sdl_service_host(host);
      thrd_sleep(&(struct timespec){.tv_nsec = 10 * 1000 * 1000}, NULL);
    }
    CHECK(flight_poll_save_file_dialog(request) == 1);
    CHECK(flight_take_save_file_dialog_error(request) == NULL);
    void *answer = flight_take_save_file_dialog_result(request);
    CHECK(answer && flight_get_file_save_dialog_result_variant(answer) == 0);
    CHECK(flight_poll_save_file_dialog(request) == 3);
    CHECK(flight_take_save_file_dialog_result(request) == NULL);
    flight_free_save_file_dialog_request(request);
    flight_free_file_save_dialog_result(answer);
  }
  flight_free_save_file_dialog_options(save_options);
  void *directory = flight_get_sdl_service_host_directory_open_dialog(host);
  void *dir_options = flight_create_open_directory_dialog_options();
  CHECK(directory && dir_options);
  CHECK(flight_set_open_directory_dialog_options_title(dir_options, "Pick folder"));
  CHECK(flight_set_open_directory_dialog_options_starting_directory(dir_options, argv[1]));
  struct pointer_result selected = {0};
  flight_show_open_directory_dialog(directory, dir_options, complete_pointer, &selected);
  CHECK(pump_until(host, &selected.calls) == 0);
  CHECK(!selected.error && selected.value);
  CHECK(flight_get_directory_open_dialog_result_variant(selected.value) == 0);
  flight_free_directory_open_dialog_result(selected.value);
  {
    CHECK(flight_request_open_directory_dialog(NULL, dir_options) == NULL);
    CHECK(flight_poll_open_directory_dialog(NULL) == -1);
    void *request = flight_request_open_directory_dialog(directory, dir_options);
    CHECK(request != NULL);
    CHECK(flight_take_open_directory_dialog_result(request) == NULL);
    for (int i = 0; i < 1000 && flight_poll_open_directory_dialog(request) == 0; ++i) {
      flight_pump_sdl_service_host(host);
      thrd_sleep(&(struct timespec){.tv_nsec = 10 * 1000 * 1000}, NULL);
    }
    CHECK(flight_poll_open_directory_dialog(request) == 1);
    CHECK(flight_take_open_directory_dialog_error(request) == NULL);
    void *answer = flight_take_open_directory_dialog_result(request);
    CHECK(answer && flight_get_directory_open_dialog_result_variant(answer) == 0);
    CHECK(flight_poll_open_directory_dialog(request) == 3);
    CHECK(flight_take_open_directory_dialog_result(request) == NULL);
    flight_free_open_directory_dialog_request(request);
    flight_free_directory_open_dialog_result(answer);
  }
  flight_free_open_directory_dialog_options(dir_options);
  CHECK(flight_destroy_sdl_service_host(host));
  printf("flight-ffi SDL file dialog host: ok\n");
  return 0;
}
