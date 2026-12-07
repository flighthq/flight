#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flight_ffi.h"

static void check(bool passed, const char *message) {
    if (!passed) {
        fprintf(stderr, "%s\n", message);
        exit(EXIT_FAILURE);
    }
}

typedef struct Receipt {
    unsigned submissions;
    unsigned releases;
} Receipt;

static uint32_t submit(void *context, const FlightPrintJob *job) {
    Receipt *receipt = context;
    receipt->submissions += 1;
    check(flight_get_print_job_page_count(job) == 2, "host sees both pages");
    for (size_t index = 0; index < 2; index += 1) {
        FlightPrintPage *page = flight_get_print_job_page(job, index);
        check(page != NULL, "host can retain each page");
        check(flight_get_print_page_width(page) == index + 1, "host sees the pages in order");
        check(flight_get_print_page_height(page) == 2 - index, "host sees both page dimensions");
        FlightArrayBufferView *view = flight_get_print_page_pixels(page);
        uint8_t pixels[8] = {0};
        check(flight_read_array_buffer_view_bytes(view, 0, pixels, sizeof pixels) == sizeof pixels,
              "host reads exactly two RGBA pixels");
        const uint8_t expected[8] = {16, 32, 64, 255, 255, 64, 32, 16};
        check(memcmp(pixels, expected, sizeof pixels) == 0, "host reads the submitted bytes");
        flight_free_array_buffer_view(view);
        flight_free_print_page(page);
    }
    return 1;
}

static void release(void *context) {
    Receipt *receipt = context;
    receipt->releases += 1;
}

int main(void) {
    FlightPrintJob *job = flight_create_print_job("Rendered pages", 210.0f, 297.0f);
    check(job != NULL, "create a paper-sized print job");
    const uint8_t bytes[8] = {16, 32, 64, 255, 255, 64, 32, 16};
    FlightArrayBufferView *view = flight_create_array_buffer_view_from_bytes(bytes, sizeof bytes);
    check(view != NULL, "create an RGBA view");
    FlightPrintPage *portrait = flight_create_print_page(view, 1, 2);
    FlightPrintPage *landscape = flight_create_print_page(view, 2, 1);
    check(portrait != NULL && landscape != NULL, "create both rendered pages");
    check(flight_create_print_page(view, 2, 2) == NULL, "reject a short pixel buffer");
    flight_add_print_job_page(job, portrait);
    flight_add_print_job_page(job, landscape);
    flight_free_print_page(portrait);
    flight_free_print_page(landscape);
    flight_free_array_buffer_view(view);

    check(flight_submit_print_job(NULL, job) == 2, "native provider absence is explicit");
    Receipt receipt = {0, 0};
    FlightHostPrintCapability *host = flight_create_host_print_capability(submit, &receipt, release);
    check(host != NULL, "install a caller-owned print capability");
    check(flight_submit_print_job(host, NULL) == 0, "a missing job cannot report submission");
    check(flight_submit_print_job(host, job) == 1, "dispatch to the supplied host");
    check(receipt.submissions == 1 && receipt.releases == 0, "submit without releasing context");
    flight_free_host_print_capability(host);
    check(receipt.releases == 1, "release the context once");
    flight_free_print_job(job);

    puts("flight-ffi print job: ok");
    return EXIT_SUCCESS;
}
