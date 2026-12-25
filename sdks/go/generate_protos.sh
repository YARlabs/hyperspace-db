#!/bin/bash
set -e

DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" >/dev/null 2>&1 && pwd )"
PROTO_DIR="$DIR/../../crates/hyperspace-proto/proto"

# Ensure tools are installed
# go install google.golang.org/protobuf/cmd/protoc-gen-go@latest
# go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@latest

mkdir -p "$DIR/proto"
protoc -I="$PROTO_DIR" \
    --go_out="$DIR/proto" --go_opt=paths=source_relative \
    --go-grpc_out="$DIR/proto" --go-grpc_opt=paths=source_relative \
    "$PROTO_DIR/hyperspace.proto"

echo "Go protos generated in $DIR/proto"
