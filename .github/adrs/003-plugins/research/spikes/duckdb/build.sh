#!/bin/sh
# build.sh <folder with the downloads> <folder for the result>: every build of the version table, with clang and DuckDB's own metadata script.
set -eu
here=$(dirname "$0") dl=$1 out=$2
v1="-I $dl/duckdb-template-c/duckdb_capi" v2="-I $dl/duckdb-headers-2.0.1"

build() { # folder, C file, extension name, ABI type, version in the metadata, compiler flags
	dir=$out/$1 src=$2 name=$3 abi=$4 version=$5
	shift 5
	mkdir -p "$dir"
	clang -std=c11 -O2 -fPIC -fvisibility=hidden -dynamiclib "$@" -o "$dir/$name.dylib" "$here/$src"
	python3 -I "$dl/duckdb-ci-tools/scripts/append_extension_metadata.py" -l "$dir/$name.dylib" -n "$name" -o "$dir/$name.duckdb_extension" \
		-p osx_arm64 -dv "$version" -ev "${EV:-0.1.0}" --abi-type "$abi" >/dev/null
	rm "$dir/$name.dylib"
}

build v1 todo_v1.c todo C_STRUCT v1.2.0 $v1
build bad bad.c bad C_STRUCT v1.2.0 $v1
for host in v1.5.5 v2.0.0 v2.0.1; do
	build v1-unstable-$host todo_v1.c todo C_STRUCT_UNSTABLE $host $v1 -DDUCKDB_EXTENSION_API_UNSTABLE_VERSION="\"$host\""
	build v2-$host todo_v2.c todo C_STRUCT_UNSTABLE $host $v2
done
