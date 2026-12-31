// todo for DuckDB's stable C interface (v1): todo_count(text) and todo_lines(text).
#define DUCKDB_EXTENSION_NAME todo
#include "duckdb_extension.h"
DUCKDB_EXTENSION_EXTERN
#include <string.h>

static const char *next_todo(const char *p, const char *end) {
	for (; p + 4 <= end; p++) {
		if (!memcmp(p, "TODO", 4)) return p;
	}
	return NULL;
}

static void todo_count(duckdb_function_info info, duckdb_data_chunk in, duckdb_vector out) {
	(void)info;
	duckdb_vector arg = duckdb_data_chunk_get_vector(in, 0);
	duckdb_string_t *text = duckdb_vector_get_data(arg);
	uint64_t *valid = duckdb_vector_get_validity(arg);
	int64_t *result = duckdb_vector_get_data(out);
	for (idx_t row = 0; row < duckdb_data_chunk_get_size(in); row++) {
		if (valid && !duckdb_validity_row_is_valid(valid, row)) {
			duckdb_vector_ensure_validity_writable(out);
			duckdb_validity_set_row_invalid(duckdb_vector_get_validity(out), row);
			continue;
		}
		const char *p = duckdb_string_t_data(&text[row]), *end = p + duckdb_string_t_length(text[row]);
		for (result[row] = 0; (p = next_todo(p, end)); p += 4) result[row]++;
	}
}

typedef struct { char *text, *at; int64_t line; } state;
static void state_free(void *p) { duckdb_free(((state *)p)->text); duckdb_free(p); }

static void lines_bind(duckdb_bind_info info) {
	duckdb_logical_type num = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT), str = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
	duckdb_bind_add_result_column(info, "line", num);
	duckdb_bind_add_result_column(info, "text", str);
	duckdb_destroy_logical_type(&num);
	duckdb_destroy_logical_type(&str);
	duckdb_value v = duckdb_bind_get_parameter(info, 0);
	state *s = duckdb_malloc(sizeof *s);
	s->text = duckdb_get_varchar(v);
	duckdb_destroy_value(&v);
	duckdb_bind_set_bind_data(info, s, state_free);
}

static void lines_init(duckdb_init_info info) {
	state *s = duckdb_init_get_bind_data(info);
	s->at = s->text;
	s->line = 0;
}

static void lines_run(duckdb_function_info info, duckdb_data_chunk out) {
	state *s = duckdb_function_get_bind_data(info);
	int64_t *line = duckdb_vector_get_data(duckdb_data_chunk_get_vector(out, 0));
	idx_t rows = 0;
	while (s->at && *s->at && rows < duckdb_vector_size()) {
		char *end = strchr(s->at, '\n'), *stop = end ? end : s->at + strlen(s->at);
		s->line++;
		if (next_todo(s->at, stop)) {
			line[rows] = s->line;
			duckdb_vector_assign_string_element_len(duckdb_data_chunk_get_vector(out, 1), rows++, s->at, stop - s->at);
		}
		s->at = end ? end + 1 : NULL;
	}
	duckdb_data_chunk_set_size(out, rows);
}

DUCKDB_EXTENSION_ENTRYPOINT(duckdb_connection con, duckdb_extension_info info, struct duckdb_extension_access *access) {
	duckdb_logical_type str = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR), num = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

	duckdb_scalar_function f = duckdb_create_scalar_function();
	duckdb_scalar_function_set_name(f, "todo_count");
	duckdb_scalar_function_add_parameter(f, str);
	duckdb_scalar_function_set_return_type(f, num);
	duckdb_scalar_function_set_function(f, todo_count);
	bool ok = duckdb_register_scalar_function(con, f) == DuckDBSuccess;
	duckdb_destroy_scalar_function(&f);

	duckdb_table_function t = duckdb_create_table_function();
	duckdb_table_function_set_name(t, "todo_lines");
	duckdb_table_function_add_parameter(t, str);
	duckdb_table_function_set_bind(t, lines_bind);
	duckdb_table_function_set_init(t, lines_init);
	duckdb_table_function_set_function(t, lines_run);
	ok = duckdb_register_table_function(con, t) == DuckDBSuccess && ok;
	duckdb_destroy_table_function(&t);

	duckdb_destroy_logical_type(&str);
	duckdb_destroy_logical_type(&num);
	if (!ok) access->set_error(info, "todo: could not register its functions");
	return ok;
}
