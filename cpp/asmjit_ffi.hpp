#ifndef ASMJIT_FFI_H
#define ASMJIT_FFI_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Operation types
typedef enum {
    OP_CONSTANT = 0,
    OP_VARIABLE_X = 1,
    OP_VARIABLE_Y = 2,
    OP_ADD = 3,
    OP_SUB = 4,
    OP_MUL = 5,
    OP_MIN = 6,
    OP_MAX = 7,
    OP_NEG = 8,
    OP_SQUARE = 9,
    OP_SQRT = 10
} OpKind;

/// Operation data union
typedef union {
    double constant_value;  // For OP_CONSTANT
    struct {                // For binary operations (ADD, SUB, MUL, MIN, MAX)
        uint32_t left;
        uint32_t right;
    } binary;
    struct {                // For unary operations (NEG, SQUARE, SQRT)
        uint32_t operand;
    } unary;
    // OP_VARIABLE_X and OP_VARIABLE_Y don't need additional data
} OpData;

/// Single operation/instruction
typedef struct {
    uint32_t id;
    OpKind kind;
    OpData data;
} COperation;

/// Program containing array of operations
typedef struct {
    COperation* operations;
    size_t count;
} CProgram;

/// Opaque JIT compiler handle
typedef struct CJitCompiler CJitCompiler;

// FFI functions
CJitCompiler* create_compiler(const CProgram* program);
double evaluate_compiler(const CJitCompiler* compiler, double x, double y);
void destroy_compiler(CJitCompiler* compiler);

#ifdef __cplusplus
}
#endif

#endif // ASMJIT_FFI_H
