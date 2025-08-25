//! Low-level FFI bindings for AsmJit C++ backend
use crate::parser::{OpCode, Program};
use std::error::Error;

unsafe extern "C" {
    fn create_compiler(program: *const CProgram) -> *mut CJitCompiler;
    fn evaluate_compiler(compiler: *const CJitCompiler, x: f64, y: f64) -> f64;
    fn destroy_compiler(compiler: *mut CJitCompiler);
}

// Compatible structures
#[repr(C)]
pub struct CJitCompiler {
    _private: [u8; 0],
}

#[repr(C)]
struct CProgram {
    operations: *const COperation,
    count: usize,
}

#[repr(C)]
struct COperation {
    id: u32,
    kind: OpKind,
    data: OpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
enum OpKind {
    Constant = 0,
    VariableX = 1,
    VariableY = 2,
    Add = 3,
    Sub = 4,
    Mul = 5,
    Min = 6,
    Max = 7,
    Neg = 8,
    Square = 9,
    Sqrt = 10,
}

#[repr(C)]
union OpData {
    constant_value: f64,
    binary: BinaryOpData,
    unary: UnaryOpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BinaryOpData {
    left: u32,
    right: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UnaryOpData {
    operand: u32,
}

/// RAII wrapper for C++ JitCompiler
pub struct JitCompilerHandle {
    compiler: *mut CJitCompiler,
}

impl JitCompilerHandle {
    pub fn new(program: &Program) -> Result<Self, Box<dyn Error>> {
        let c_operations = convert_program(program)?;
        let c_program = CProgram {
            operations: c_operations.as_ptr(),
            count: c_operations.len(),
        };

        let compiler = unsafe { create_compiler(&c_program) };
        if compiler.is_null() {
            return Err("Failed to create AsmJit compiler".into());
        }

        Ok(JitCompilerHandle { compiler })
    }

    pub fn evaluate(&self, x: f64, y: f64) -> f64 {
        unsafe { evaluate_compiler(self.compiler, x, y) }
    }
}

impl Drop for JitCompilerHandle {
    fn drop(&mut self) {
        if !self.compiler.is_null() {
            unsafe { destroy_compiler(self.compiler) };
        }
    }
}

// Ensure thread safety
unsafe impl Send for JitCompilerHandle {}
unsafe impl Sync for JitCompilerHandle {}

/// Converts Rust Program to COperation array
fn convert_program(program: &Program) -> Result<Vec<COperation>, Box<dyn Error>> {
    let mut c_operations = Vec::with_capacity(program.vals.len());

    for instruction in &program.vals {
        let (kind, data) = convert_opcode(&instruction.op)?;
        c_operations.push(COperation {
            id: instruction.id as u32,
            kind,
            data,
        });
    }

    Ok(c_operations)
}

/// Converts Rust OpCode to C OpKind and OpData
fn convert_opcode(op: &OpCode) -> Result<(OpKind, OpData), Box<dyn Error>> {
    let (kind, data) = match op {
        OpCode::Const(value) => (
            OpKind::Constant,
            OpData {
                constant_value: *value,
            },
        ),
        OpCode::VarX => (
            OpKind::VariableX,
            OpData {
                constant_value: 0.0,
            }, // Unused
        ),
        OpCode::VarY => (
            OpKind::VariableY,
            OpData {
                constant_value: 0.0,
            }, // Unused
        ),
        OpCode::Add(left, right) => (
            OpKind::Add,
            OpData {
                binary: BinaryOpData {
                    left: *left as u32,
                    right: *right as u32,
                },
            },
        ),
        OpCode::Sub(left, right) => (
            OpKind::Sub,
            OpData {
                binary: BinaryOpData {
                    left: *left as u32,
                    right: *right as u32,
                },
            },
        ),
        OpCode::Mul(left, right) => (
            OpKind::Mul,
            OpData {
                binary: BinaryOpData {
                    left: *left as u32,
                    right: *right as u32,
                },
            },
        ),
        OpCode::Min(left, right) => (
            OpKind::Min,
            OpData {
                binary: BinaryOpData {
                    left: *left as u32,
                    right: *right as u32,
                },
            },
        ),
        OpCode::Max(left, right) => (
            OpKind::Max,
            OpData {
                binary: BinaryOpData {
                    left: *left as u32,
                    right: *right as u32,
                },
            },
        ),
        OpCode::Neg(operand) => (
            OpKind::Neg,
            OpData {
                unary: UnaryOpData {
                    operand: *operand as u32,
                },
            },
        ),
        OpCode::Square(operand) => (
            OpKind::Square,
            OpData {
                unary: UnaryOpData {
                    operand: *operand as u32,
                },
            },
        ),
        OpCode::Sqrt(operand) => (
            OpKind::Sqrt,
            OpData {
                unary: UnaryOpData {
                    operand: *operand as u32,
                },
            },
        ),
    };

    Ok((kind, data))
}
