cmake_minimum_required(VERSION 3.14)
project(hyperspace_cpp_sdk)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(gRPC REQUIRED)
find_package(Protobuf REQUIRED)
find_package(OpenSSL REQUIRED)

# Generated C++ protobuf code only compiles with the protobuf version that generated it, so
# generate it with the installed protoc. The checked-in copy is the fallback.
set(HYPERSPACE_STUBS ${CMAKE_CURRENT_SOURCE_DIR}/proto)
set(HYPERSPACE_PROTO_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../../crates/hyperspace-proto/proto
    CACHE PATH "Directory with hyperspace.proto")
find_program(HYPERSPACE_GRPC_CPP_PLUGIN grpc_cpp_plugin)
if(EXISTS ${HYPERSPACE_PROTO_DIR}/hyperspace.proto AND Protobuf_PROTOC_EXECUTABLE
        AND HYPERSPACE_GRPC_CPP_PLUGIN)
    set(HYPERSPACE_STUBS ${CMAKE_CURRENT_BINARY_DIR}/proto)
    file(MAKE_DIRECTORY ${HYPERSPACE_STUBS})
    add_custom_command(
        OUTPUT ${HYPERSPACE_STUBS}/hyperspace.pb.cc ${HYPERSPACE_STUBS}/hyperspace.pb.h
               ${HYPERSPACE_STUBS}/hyperspace.grpc.pb.cc ${HYPERSPACE_STUBS}/hyperspace.grpc.pb.h
        COMMAND ${Protobuf_PROTOC_EXECUTABLE} -I${HYPERSPACE_PROTO_DIR}
                --cpp_out=${HYPERSPACE_STUBS} --grpc_out=${HYPERSPACE_STUBS}
                --plugin=protoc-gen-grpc=${HYPERSPACE_GRPC_CPP_PLUGIN}
                ${HYPERSPACE_PROTO_DIR}/hyperspace.proto
        DEPENDS ${HYPERSPACE_PROTO_DIR}/hyperspace.proto)
endif()

include_directories(
    ${CMAKE_CURRENT_SOURCE_DIR}/include
    ${HYPERSPACE_STUBS}
)

# Core SDK Library
add_library(hyperspace_sdk 
    src/client.cpp
    ${HYPERSPACE_STUBS}/hyperspace.pb.cc
    ${HYPERSPACE_STUBS}/hyperspace.grpc.pb.cc
)
target_link_libraries(hyperspace_sdk PUBLIC gRPC::grpc++ protobuf::libprotobuf OpenSSL::Crypto)

# Integration test (needs a running server; see tests/integration_test.cpp).
option(HYPERSPACE_BUILD_TESTS "Build the C++ SDK integration test" ON)
if(HYPERSPACE_BUILD_TESTS)
    add_executable(hyperspace_sdk_integration_test tests/integration_test.cpp)
    target_link_libraries(hyperspace_sdk_integration_test PRIVATE hyperspace_sdk)
endif()
