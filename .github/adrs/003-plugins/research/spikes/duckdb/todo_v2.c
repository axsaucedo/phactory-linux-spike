// todo_count(text) for DuckDB's new C interface (v2). None of it is stable yet, so it must ask for the unstable part.
#define DUCKDB_EXTENSION_NAME todo
#define DUCKDB_V2_API_ALLOW_UNSTABLE 1
#include "duckdb_extension_v2.h"
DUCKDB_EXTENSION_EXTERN
#include <string.h>

#define TRY(call) if ((call) != DUCKDB_V2_ERROR_NONE) return

static void todo_count(duckdb_v2_scalar_function_exec_info_handle info, duckdb_v2_context_handle ctx, duckdb_v2_error_info_handle *err) {
	(void)ctx;
	idx_t rows;
	duckdb_v2_vector_handle arg, out;
	duckdb_v2_vector_view in;
	int64_t *result;
	TRY(duckdb_v2_scalar_function_exec_get_row_count(info, &rows, err));
	TRY(duckdb_v2_scalar_function_exec_get_arg(info, 0, &arg, err));
	TRY(duckdb_v2_scalar_function_exec_get_result(info, &out, err));
	TRY(duckdb_v2_vector_get_view(arg, &in, err));
	TRY(duckdb_v2_vector_set_size(out, rows, err)); // before set_null, which refuses a row beyond the size
	TRY(duckdb_v2_vector_get_data_mutable(out, (void **)&result, err));
	for (idx_t row = 0; row < rows; row++) {
		idx_t i = in.sel ? in.sel[row] : row;
		if (in.validity && !(in.validity[i / 64] >> (i % 64) & 1)) {
			TRY(duckdb_v2_vector_set_null(out, row, err));
			continue;
		}
		const duckdb_v2_varchar_t *text = (const duckdb_v2_varchar_t *)in.data + i;
		uint32_t len = text->value.inlined.length;
		const char *p = len <= DUCKDB_V2_BYTES_INLINE_LENGTH ? text->value.inlined.inlined : text->value.pointer.ptr;
		result[row] = 0;
		for (const char *end = p + len; p + 4 <= end; p++) {
			if (!memcmp(p, "TODO", 4)) result[row]++, p += 3;
		}
	}
}

DUCKDB_EXTENSION_ENTRYPOINT(duckdb_v2_extension_handle ext, duckdb_v2_context_handle ctx, duckdb_v2_error_info_handle *err) {
	duckdb_v2_factory_handle factory;
	duckdb_v2_logical_type_handle str, num;
	duckdb_v2_scalar_function_handle f;
	duckdb_v2_function_signature_handle sig;
	duckdb_v2_identifier_t name = {"todo_count", 10}, param = {"text", 4};
	TRY(duckdb_v2_context_get_factory(ctx, &factory, err));
	TRY(duckdb_v2_factory_create_type_from_id(factory, DUCKDB_V2_LOGICAL_TYPE_ID_VARCHAR, NULL, NULL, 0, &str, err));
	TRY(duckdb_v2_factory_create_type_from_id(factory, DUCKDB_V2_LOGICAL_TYPE_ID_BIGINT, NULL, NULL, 0, &num, err));
	TRY(duckdb_v2_scalar_function_create(factory, &f, err));
	TRY(duckdb_v2_scalar_function_set_name(f, &name, err));
	TRY(duckdb_v2_scalar_function_get_signature(f, &sig, err));
	TRY(duckdb_v2_function_signature_add_parameter(sig, &param, str, NULL, DUCKDB_V2_FUNCTION_PARAMETER_KIND_STANDARD, err));
	TRY(duckdb_v2_function_signature_set_return_type(sig, num, err));
	TRY(duckdb_v2_scalar_function_set_exec_callback(f, todo_count, err));
	TRY(duckdb_v2_extension_register_scalar_function(ext, f, err));
	duckdb_v2_scalar_function_destroy(&f);
	duckdb_v2_logical_type_destroy(&str);
	duckdb_v2_logical_type_destroy(&num);
}
