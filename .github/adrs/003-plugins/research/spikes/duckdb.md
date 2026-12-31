# Spike 3: DuckDB

**The hypothesis held.** One file built on the stable C interface (v1) loaded unchanged in 1.5.5, 2.0.0 and 2.0.1. One on the new interface (v2) was refused from 2.0.1 to 2.0.0, and rightly: with the check switched off, it called the wrong function. But the stable one survived because 2.0 **serves both interfaces side by side**, each with its own entry point and function table. A promise to keep old calls was enough for the author. The host still had to carry two versions.

Run on 2026-12-25 on macOS arm64 in sandbox homes. "Read" marks what I only read, in the source at tag v2.0.1 or in the 2.0 documentation.

**Telemetry.** I found no telemetry or update check in the strings of the three programs. DuckDB does fetch known extensions by itself (`autoinstall_known_extensions`, on by default). I turned that off for the version and install runs.

## 1. What the author writes

`duckdb/todo_v1.c`, 93 lines: `todo_count(text)` and a table function `todo_lines(text)`. `duckdb/todo_v2.c`, 57 lines: only `todo_count`. The parts, by their names:

| | v1 | v2 |
|---|---|---|
| Header | `duckdb_extension.h` | `duckdb_extension_v2.h` |
| Entry point (from `DUCKDB_EXTENSION_ENTRYPOINT`) | `todo_init_c_api` | `todo_init_c_api_v2` |
| Function table | `duckdb_ext_api_v1` | `duckdb_ext_api_v2` |
| `abi_type` in the metadata | `C_STRUCT` | `C_STRUCT_UNSTABLE` |
| `duckdb_version` in the metadata | lowest C API version, `v1.2.0` | exact DuckDB version, `v2.0.1` |

The metadata is the last 512 bytes of the file: eight fields of 32 bytes and a signature of 256. The host reads it **before** it loads any code. The entry point then asks `get_api` for a version.

## 2. Install, update, pin, turn off, remove

- `INSTALL '<file>'` copies it to `~/.duckdb/extensions/<DuckDB version>/osx_arm64/`, with an `.info` file on its origin. `INSTALL todo FROM '<folder>'` expects `<folder>/<DuckDB version>/<platform>/todo.duckdb_extension.gz`.- `UPDATE EXTENSIONS` reports `UPDATED|0.1.0|0.2.0`, or `NOT_A_REPOSITORY` for one installed from a file. Another origin is refused until `FORCE INSTALL`, with both origins named.
- `INSTALL todo FROM '<folder>' VERSION '0.1.0'` works, but the pin is not kept: the next update moved it to 0.2.0.
- **A new DuckDB has none of your extensions.** After 1.5.5 to 2.0.1, `LOAD todo` said `not found`, and `UPDATE EXTENSIONS` listed nothing. The stable file would have worked.
- I found no command to remove or disable: `UNINSTALL` is a syntax error. I deleted the file by hand; the `.info` file and the folders of other versions stay.

**Signatures.** Without `-unsigned`, both `INSTALL` and `LOAD` refuse an unsigned file. `-unsigned` lets in everything for the whole process and cannot be set later. New in 2.0: `CREATE EXTENSION REPOSITORY` pins a publisher's key. With a local folder and a throwaway key my signed extension loaded without `-unsigned`, but only by `LOAD todo FROM spike`. This needed `allow_extension_repositories = 'allowed'`.

## 3 and 4. Drawing and talking to the host

It adds functions, and the shell draws their result as a table. The host calls the extension in its own process, with full rights. I did not look for events.

## 5. Every build on every version

| Build (`abi_type`, version) | 1.5.5 | 2.0.0 | 2.0.1 |
|---|---|---|---|
| v1 `C_STRUCT` v1.2.0 | works | works | works |
| v1 `C_STRUCT_UNSTABLE` v1.5.5 | works | A | A |
| v1 `C_STRUCT_UNSTABLE` v2.0.0 | A | B | A |
| v1 `C_STRUCT_UNSTABLE` v2.0.1 | A | A | B |
| v2 `C_STRUCT_UNSTABLE` v1.5.5 | C | A | A |
| v2 `C_STRUCT_UNSTABLE` v2.0.0 (*) | A | D | A |
| v2 `C_STRUCT_UNSTABLE` v2.0.1 | A | A | works |

- **A**: `The file was built specifically for DuckDB version 'v2.0.1' and can only be loaded with that version of DuckDB. (this version of DuckDB is 'v2.0.0')`, with the versions of the pair.
- **B**: `did not contain function "todo_init_c_api_v2". Extensions built against the unstable C API, or against C API v2.x.y, must use the entrypoint from duckdb_extension_v2.h. To keep using the V1 C API, pin it with build_loadable_extension_capi(todo 1 5 6 ...)`
- **C**: `did not contain function "todo_init_c_api": ... symbol not found`
- **D**: `The 'description' argument to 'duckdb_v2_function_docs_set_description' cannot be null`

(*) Built with the 2.0.1 headers, the only ones we have, and marked v2.0.0. My code never calls the function in D. Version 2.0.1 put new entries at the front of the table, so every later call landed on another function (header comparison, read). The real 2.0.1 build failed the same way on 2.0.0 under `allow_extensions_metadata_mismatch`.

**What "stable" covered.** 1.5.5 accepts only C API v1.2.0 and lower, 2.0.x up to v1.5.6. The stable table kept its order. Two names changed in the header (`duckdb_create_varint` became `duckdb_create_bignum`), so old files run but old source may not compile.
## 6. A bad extension (`duckdb/bad.c`)

| What it does | What happened |
|---|---|
| Returns an error | `Invalid Input Error: todo: no such folder`. |
| Crashes | The whole shell dies: `Segmentation fault: 11`, without the extension's name. |
| Loops | The first and second ctrl+c do nothing. **The third ends DuckDB**, without a message. The data on disk survived. |
| Floods, 1,000,000 lines | All of it goes to the terminal, mixed with the results. |
| Leaves a child | It outlived DuckDB. |
| Replaced, other version | `Metadata mismatch detected when loading extension`, with the advice to `FORCE INSTALL`. |
| **Replaced, same version, other code** | **Loaded in silence** with `-unsigned`. A signed one was refused. |
| One changed byte in the file | macOS killed DuckDB (exit 137), no message. Most likely Apple's code signature check, not DuckDB. |

Metadata edited by hand: v1.9.0 gives `we can only load extensions built for DuckDB C API 'v1.5.6' and lower`, and another platform is named as such. An unknown `abi_type` gives an `INTERNAL Error` with a stack trace. Metadata that claims v1.2.0 for code that wants v1.5.6 passes the first check, and `get_api` stops it on 1.5.5.

## 7. What the author sees

Mostly enough for an agent: the wrong value, the allowed one, often the way out. v2 also caught my own mistake (`row out of range in duckdb_v2_vector_set_null`): the size must be set first, which only the header says. A crash tells nothing.

## What ph should take

A versioned interface between separate programs can take:

- **Two kinds of promise, declared in the manifest and checked before anything starts**: "needs interface 1.2 or higher", or "uses unfinished parts, only for ph 0.9.3".
- **Unfinished calls kept apart**, usable only with the exact version. That let DuckDB change v2 in a patch release.
- **The old major served beside the new one**, chosen by what the plugin declares.
- A second check at the first message, because a manifest can be wrong.
- Refusals with both versions and the way out. Another origin only by force.

It cannot take:

- The function table. Its danger, a call landing on another function, does not exist when calls have names. ph needs less strictness: an unknown call can be refused by itself.
- The meaning of a call. No version check sees that a field now means something else. Only tests of old plugins against a new ph do.

## What ph should avoid

- Plugins stored per host version, so that an upgrade silently loses them. Keep them and check again.
- A pin that the next update forgets, and no command to remove.
- One switch that lets in everything. Approve one plugin, by the hash of its content, not by its version number.

## Not run

`INSTALL ... FROM community` and repositories by host over https. Read: community submissions are not reviewed, but their source must be public, and a custom repository's code is not reviewed either. Also not run: a v2 build with 2.0.0's own headers, a 1.5.6 host, C++ extensions, Linux and Windows.
