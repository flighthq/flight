/* Strict-C proof for owned Flight document fields and retained validator schemas. */

#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

#include "flight_ffi.h"

typedef struct ValidatorContext {
  int calls;
  int releases;
} ValidatorContext;

static bool validate_present_string(void *opaque, void *value) {
  ValidatorContext *context = (ValidatorContext *)opaque;
  context->calls += 1;
  return value != NULL;
}

static void release_validator(void *opaque) {
  ValidatorContext *context = (ValidatorContext *)opaque;
  context->releases += 1;
}

static int check(int ok, const char *what) {
  if (!ok) {
    printf("flight-ffi scene document field carriers: FAILED %s\n", what);
  }
  return ok;
}

int main(void) {
  int ok = 1;
  ValidatorContext context = {0, 0};
  void *fields = flight_create_flight_document_fields();
  void *schema = flight_create_flight_document_field_schema(
      "title", true, validate_present_string, &context, release_validator);
  ok &= check(fields != NULL && schema != NULL, "create carriers");
  ok &= check(flight_set_flight_document_fields_string(fields, "title", "Flight"),
              "insert string field");
  ok &= check(flight_get_flight_document_field_schema_required(schema),
              "read required schema flag");
  ok &= check(!flight_has_flight_document_field_schema_default_value(schema),
              "schema starts without default");

  void *refusal = flight_check_flight_document_fields(fields, schema, 1, 0, "fields");
  ok &= check(refusal == NULL && context.calls == 1,
              "validator accepts present field");

  ok &= check(flight_set_flight_document_field_schema_name(schema, "missing"),
              "rename schema");
  refusal = flight_check_flight_document_fields(fields, schema, 1, 0, "fields");
  ok &= check(refusal != NULL && context.calls == 1,
              "required missing field refuses before callback");
  flight_free_flight_document_refusal_explanation(refusal);

  flight_free_flight_document_fields(fields);
  ok &= check(context.releases == 0, "fields do not own validator context");
  flight_free_flight_document_field_schema(schema);
  ok &= check(context.releases == 1, "schema releases validator context once");

  if (!ok) {
    return 1;
  }
  printf("flight-ffi scene document field carriers: ok\n");
  return 0;
}
