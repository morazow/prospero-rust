cmake_minimum_required(VERSION 3.22.1)
include(CMakeDependentOption)

project(asmjit_ffi)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(CMAKE_CXX_WARNINGS "-Wall -Wextra -pedantic-errors -Werror=extra -Werror=all -Werror=delete-non-virtual-dtor -Werror=deprecated -Werror=array-bounds -Werror=ignored-qualifiers -Werror=sign-compare -Wno-gnu-anonymous-struct -Wno-nested-anon-types")

if (CMAKE_CXX_COMPILER_ID MATCHES "Clang")
    set(CMAKE_CXX_WARNINGS "${CMAKE_CXX_WARNINGS} -Wpedantic-macros -Werror=integer-overflow -Werror=return-type -Werror=return-stack-address  -Werror=writable-strings")
else ()
    set(CMAKE_CXX_WARNINGS "${CMAKE_CXX_WARNINGS} -Woverflow -Werror=return-type -Werror=return-local-addr  -Werror=write-strings")
endif ()
set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} ${CMAKE_CXX_WARNINGS} -fpermissive -fno-omit-frame-pointer")

set(CMAKE_CXX_FLAGS_DEBUG "${CMAKE_CXX_FLAGS_DEBUG} -g")
set(CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_DEBUG} -O3")

set(LIBRARIES_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../libraries)

# Set AsmJit directory for FFI to find it
set(ASMJIT_DIR "${LIBRARIES_DIR}/asmjit" CACHE PATH "AsmJit directory")

# Configure AsmJit build options
set(ASMJIT_STATIC ON CACHE BOOL "Build AsmJit as static library")
set(ASMJIT_BUILD_RELEASE ON CACHE BOOL "Build AsmJit in release mode")
set(ASMJIT_NO_FOREIGN ON CACHE BOOL "Disable foreign code")
set(ASMJIT_NO_DEPRECATED ON CACHE BOOL "Disable deprecated APIs")

# Add AsmJit as a subdirectory
add_subdirectory(${ASMJIT_DIR} ${CMAKE_BINARY_DIR}/asmjit)

# Create the FFI wrapper library
add_library(asmjit_ffi STATIC
    asmjit_ffi.cpp
    asmjit_ffi.hpp
)

# Link against AsmJit
target_link_libraries(asmjit_ffi PUBLIC asmjit::asmjit)
target_include_directories(asmjit_ffi PUBLIC .)
target_include_directories(asmjit_ffi PRIVATE ${ASMJIT_DIR}/src)
