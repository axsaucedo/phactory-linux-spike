#!/bin/sh
# Build the referee's runner and the fake programs into runner/bin. Pure Go, no cgo.
set -e
cd "$(dirname "$0")"
CGO_ENABLED=0 go build -o bin/runner ./cmd/runner
CGO_ENABLED=0 go build -o bin/phfake ./cmd/phfake
