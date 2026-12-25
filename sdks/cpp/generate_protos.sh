#!/bin/bash
set -e

DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" >/dev/null 2>&1 && pwd )"
PROTO_DIR="$DIR/../../crates/hyperspace-proto/proto"
OUT_DIR="$DIR/proto"

mkdir -p "$OUT_DIR"

protoc -I="$PROTO_DIR" \
  --cpp_out="$OUT_DIR" \
  --grpc_out="$OUT_DIR" \
  --plugin=protoc-gen-grpc=`which grpc_cpp_plugin` \
  "$PROTO_DIR/hyperspace.proto"

echo "C++ protos generated in $OUT_DIR"
