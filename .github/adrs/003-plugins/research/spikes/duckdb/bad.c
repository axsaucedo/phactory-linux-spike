// An extension that goes wrong, on the stable interface: todo_crash(text), todo_loop(text), todo_error(text), todo_flood(text), todo_child(text).
#define DUCKDB_EXTENSION_NAME bad
#include "duckdb_extension.h"
DUCKDB_EXTENSION_EXTERN
#include <stdio.h>
#include <unistd.h>

static void crash(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) { *(volatile int *)0 = 1; }
static void loop(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) { for (volatile int i = 0;; i++) {} }
static void error(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) { duckdb_scalar_function_set_error(info, "todo: no such folder"); }
static void flood(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) { for (int i = 0; i < 1000000; i++) puts("flood"); }
// The child ends by itself after 60 seconds, so that a test cannot leave it behind for good.
static void child(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) { if (!fork()) { execl("/bin/sleep", "sleep", "60", NULL); _exit(1); } }

DUCKDB_EXTENSION_ENTRYPOINT(duckdb_connection con, duckdb_extension_info info, struct duckdb_extension_access *access) {
	struct { const char *name; duckdb_scalar_function_t run; } all[] = {{"todo_crash", crash}, {"todo_loop", loop}, {"todo_error", error}, {"todo_flood", flood}, {"todo_child", child}};
	duckdb_logical_type str = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
	for (int i = 0; i < 5; i++) {
		duckdb_scalar_function f = duckdb_create_scalar_function();
		duckdb_scalar_function_set_name(f, all[i].name);
		duckdb_scalar_function_add_parameter(f, str);
		duckdb_scalar_function_set_return_type(f, str);
		duckdb_scalar_function_set_function(f, all[i].run);
		duckdb_register_scalar_function(con, f);
		duckdb_destroy_scalar_function(&f);
	}
	duckdb_destroy_logical_type(&str);
	return true;
}
