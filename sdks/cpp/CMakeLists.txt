cmake_minimum_required(VERSION 3.16)
project(softmanager_cpp_sdk VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(OpenSSL REQUIRED)
find_package(CURL REQUIRED)
find_package(nlohmann_json 3.2.0 REQUIRED)

add_library(softmanager_sdk
  src/canonical_json.cpp
  src/crypto.cpp
  src/lease.cpp
  src/client.cpp
)
add_library(Softmanager::Sdk ALIAS softmanager_sdk)

target_include_directories(softmanager_sdk
  PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>
)

target_link_libraries(softmanager_sdk
  PUBLIC
    OpenSSL::Crypto
    CURL::libcurl
    nlohmann_json::nlohmann_json
)

enable_testing()
add_executable(softmanager_lease_vector_test tests/lease_vector_test.cpp)
target_link_libraries(softmanager_lease_vector_test PRIVATE softmanager_sdk)
target_compile_definitions(softmanager_lease_vector_test PRIVATE
  SOFTMANAGER_VECTORS_DIR="${CMAKE_CURRENT_SOURCE_DIR}/../shared-test-vectors"
)
add_test(NAME lease_vector COMMAND softmanager_lease_vector_test)

add_executable(softmanager_sample_activate examples/sample_activate.cpp)
target_link_libraries(softmanager_sample_activate PRIVATE softmanager_sdk)
