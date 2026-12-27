/* Calls stock Flight functions and an add-on's own from one library. */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "flight_ffi.h"

float addon_fixture_get_node2d_alpha(const FlightNode *node);
FlightNode *addon_fixture_clone_node(const FlightNode *node);
bool addon_fixture_is_shape(const FlightNode *node);
uint32_t addon_fixture_count_null_refusals(void);

#define CHECK(condition)                                                      \
    do {                                                                      \
        if (!(condition)) {                                                   \
            fprintf(stderr, "line %d: %s\n", __LINE__, #condition);           \
            return 1;                                                         \
        }                                                                     \
    } while (0)

#ifdef FLIGHT_HOST_SDL
/* The fields and their order are AddonFixtureHandles in src/lib.rs. */
typedef struct AddonFixtureHandles {
    void *gl_state;
    void *gl_proxies;
    FlightGlContext *sdl_host;
    FlightNativeWindow *sdl_window;
    FlightSdlServiceHost *sdl_services;
    FlightTextHost *text_host;
    FlightWinitHost *winit_host;
    FlightNativeWindow *winit_window;
    void *wgpu_state;
    FlightWgpuRenderPassHandle *wgpu_pass;
} AddonFixtureHandles;

uint32_t addon_fixture_read_native_handles(const AddonFixtureHandles *handles);
bool addon_fixture_holds_wgpu_state_claim(void *state);

/* Lends every native handle through the seam while it is live, and refuses each once released. */
static int check_native_handles(void) {
    const uint32_t all = (1u << 10) - 1;
    const uint32_t wgpu_state = 1u << 8, wgpu_pass = 1u << 9;
    AddonFixtureHandles handles = {0};
    CHECK(addon_fixture_read_native_handles(&handles) == 0);

    /* Before any GL context: wgpu's own EGL context cannot become current while a GLX one is. */
    handles.winit_host = flight_create_winit_host("addon fixture", 32, 32, false, 0);
    CHECK(handles.winit_host != NULL);

    /* The host and the window are separate SDL windows, so each lends its own SDL host. */
    void *options = flight_create_sdl_host_options("addon fixture", 32, 32, false);
    FlightNativeEventLoop *sdl_loop = flight_create_sdl_native_event_loop();
    handles.sdl_window = flight_create_sdl_native_gl_window(sdl_loop, options, NULL);
    handles.sdl_host = flight_create_sdl_host_on_native_event_loop(sdl_loop, options);
    CHECK(handles.sdl_window != NULL && handles.sdl_host != NULL);
    CHECK(flight_make_sdl_host_gl_context_current(handles.sdl_host));
    handles.gl_state = flight_create_gl_render_state(handles.sdl_host, NULL);
    handles.gl_proxies = flight_create_gl_scene_2d_render_proxies(handles.sdl_host);
    CHECK(handles.gl_state != NULL && handles.gl_proxies != NULL);

    handles.sdl_services = flight_create_sdl_service_host(ADDON_FIXTURE_STORAGE, "addon-fixture");
    handles.text_host = flight_create_text_host(NULL);
    CHECK(handles.sdl_services != NULL && handles.text_host != NULL);

    FlightHeadlessHost *headless = flight_create_headless_host(NULL);
    CHECK(headless != NULL);
    handles.wgpu_state =
        flight_create_wgpu_render_state(flight_get_headless_host_wgpu_device(headless), NULL);
    void *target = flight_create_headless_host_render_target(headless, 8, 8);
    CHECK(handles.wgpu_state != NULL && target != NULL);

    /* No winit window handle yet: a process has one winit loop, and the host owns it. */
    const uint32_t winit_window = 1u << 7;
    uint32_t read = addon_fixture_read_native_handles(&handles);
    CHECK(read == (all & ~(wgpu_pass | winit_window)));
    CHECK(addon_fixture_holds_wgpu_state_claim(handles.wgpu_state));

    handles.wgpu_pass = flight_begin_wgpu_render_pass(handles.wgpu_state, target, NULL);
    CHECK(handles.wgpu_pass != NULL);
    read = addon_fixture_read_native_handles(&handles);
    CHECK((read & wgpu_pass) != 0 && (read & wgpu_state) == 0);
    CHECK(flight_end_wgpu_render_pass(handles.wgpu_pass));
    read = addon_fixture_read_native_handles(&handles);
    CHECK((read & wgpu_pass) == 0 && (read & wgpu_state) != 0);
    flight_free_wgpu_render_pass_handle(handles.wgpu_pass);

    /* A window of one backend is refused by the other backend's function. */
    AddonFixtureHandles crossed = {0};
    crossed.winit_window = handles.sdl_window;
    CHECK(addon_fixture_read_native_handles(&crossed) == 0);

    /* Token handles stay refused after release; the WGPU state is a real pointer, so it is cleared. */
    flight_free_wgpu_render_state(handles.wgpu_state);
    handles.wgpu_state = NULL;
    flight_destroy_headless_host(headless);
    CHECK(flight_destroy_winit_host(handles.winit_host));
    flight_dispose_text_host(handles.text_host);
    CHECK(flight_destroy_sdl_service_host(handles.sdl_services));
    flight_free_gl_scene_2d_render_proxies(handles.gl_proxies);
    flight_free_gl_render_state(handles.gl_state);
    flight_destroy_sdl_host(handles.sdl_host);
    CHECK(flight_destroy_native_window(handles.sdl_window));
    handles.sdl_host = NULL;
    handles.sdl_window = NULL;
    handles.winit_host = NULL;
    CHECK(addon_fixture_read_native_handles(&handles) == 0);
    CHECK(flight_destroy_native_event_loop(sdl_loop));
    flight_free_sdl_host_options(options);
    return 0;
}
#endif

int main(void) {
    /* The surface is the stock one, so a binding built against the stock header accepts it. */
    char *version = flight_get_ffi_version();
    CHECK(version != NULL && strcmp(version, FLIGHT_FFI_VERSION) == 0);
    flight_free_string(version);

    FlightNode *shape = flight_create_shape();
    FlightNode *object = flight_create_display_object();
    CHECK(shape != NULL && object != NULL);

    CHECK(flight_set_node2d_alpha(shape, 0.25f));
    CHECK(addon_fixture_get_node2d_alpha(shape) == 0.25f);
    CHECK(addon_fixture_get_node2d_alpha(object) == 1.0f);
    CHECK(addon_fixture_get_node2d_alpha(NULL) == -1.0f);

    CHECK(addon_fixture_is_shape(shape));
    CHECK(!addon_fixture_is_shape(object));
    CHECK(!addon_fixture_is_shape(NULL));

    /* A handle the add-on makes is one the stock functions accept, and it keeps the node alive. */
    FlightNode *clone = addon_fixture_clone_node(shape);
    CHECK(clone != NULL && clone != shape);
    CHECK(flight_node_equals(clone, shape));
    flight_free_node(shape);
    CHECK(flight_get_node2d_alpha(clone) == 0.25f);
    CHECK(addon_fixture_is_shape(clone));
    CHECK(addon_fixture_clone_node(NULL) == NULL);

    CHECK(addon_fixture_count_null_refusals() == ADDON_FIXTURE_LENDING_FUNCTIONS);

    flight_free_node(clone);
    flight_free_node(object);
#ifdef FLIGHT_HOST_SDL
    if (check_native_handles() != 0) return 1;
#endif
    puts("ADDON_SEAM_OK");
    return 0;
}
