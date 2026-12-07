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

static void check_text(char *actual, const char *expected) {
    check(actual != NULL && strcmp(actual, expected) == 0, expected);
    flight_free_string(actual);
}

int main(void) {
    FlightCookieJar *jar = flight_create_cookie_jar("test\n*.branch.test\n!public.branch.test");
    check(jar != NULL, "create a jar with caller-supplied suffix rules");
    const char *url = "https://site.test/store/add";
    check(!flight_store_cookie_jar_set_cookie(jar, url, "wrong=1; Domain=test", 100),
          "reject a public suffix");
    check(flight_store_cookie_jar_set_cookie(jar, url, "scope=wide; Path=/", 100), "store root cookie");
    check(flight_store_cookie_jar_set_cookie(jar, url, "scope=narrow; Max-Age=2; Secure", 100),
          "store the secure cookie with the default path");
    check_text(flight_format_cookie_jar_header(jar, url, 101), "scope=narrow; scope=wide");
    check_text(flight_format_cookie_jar_header(jar, "http://site.test/store/add", 101), "scope=wide");
    check_text(flight_format_cookie_jar_header(jar, url, 102), "scope=wide");
    flight_free_cookie_jar(jar);

    FlightSetCookie *set_cookie =
        flight_parse_set_cookie_header("test=a; Expires=Thu, 01-Jan-70 00:00:01 GMT; HttpOnly");
    check(set_cookie != NULL, "parse Set-Cookie with an Expires comma");
    check_text(flight_format_set_cookie_header(set_cookie),
               "test=a; Expires=Thu, 01 Jan 1970 00:00:01 GMT; HttpOnly");
    flight_free_set_cookie(set_cookie);

    void *parsed = flight_parse_cookie_header("test=a; test=b");
    check(parsed != NULL && flight_parse_cookie_header_result_len(parsed) == 2,
          "parse two ordered pairs");
    check_text(flight_get_cookie_pair_value(flight_parse_cookie_header_result_get(parsed, 1)), "b");
    check_text(flight_format_cookie_header(flight_parse_cookie_header_result_get(parsed, 0), 2),
               "test=a; test=b");
    flight_parse_cookie_header_result_free(parsed);
    puts("flight-ffi net cookies: ok");
    return EXIT_SUCCESS;
}
