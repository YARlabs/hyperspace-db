#!/usr/bin/env bash
set -e

export PATH="$HOME/flutter/bin/cache/dart-sdk/bin:$HOME/.pub-cache/bin:$PATH"

# Creates the output directory
mkdir -p lib/src/generated

# Install grpc plugin for dart locally if not present
# dart pub global activate protoc_plugin

# Generates the Dart stubs
protoc -I=../../crates/hyperspace-proto/proto \
    --dart_out=grpc:lib/src/generated \
    ../../crates/hyperspace-proto/proto/hyperspace.proto

echo "✅ Dart gRPC Stubs generated in lib/src/generated."
