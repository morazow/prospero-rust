//! Low-level FFI bindings for AsmJit C++ backend
use crate::parser::{OpCode, Program};
use std::error::Error;
use std::ffi::CString;

unsafe extern "C" {
    fn create_compiler(program: *const CppProgram) -> *mut CppJitCompiler;
    fn evaluate(compiler: *const CppJitCompiler, x: f64, y: f64) -> f64;
    fn destroy_compiler(compiler: *const CppJitCompiler);

    // C++ object creation functions
    fn create_cpp_program(instructions: *const *mut CppInstruction, size: usize)
    -> *mut CppProgram;
    fn destroy_cpp_program(program: *mut CppProgram);
    fn create_constant_operation(value: f64) -> *mut CppOperation;
    fn create_variable_operation(name: *const std::os::raw::c_char) -> *mut CppOperation;
    fn create_add_operation(left: u32, right: u32) -> *mut CppOperation;
    fn create_sub_operation(left: u32, right: u32) -> *mut CppOperation;
    fn create_mul_operation(left: u32, right: u32) -> *mut CppOperation;
    fn create_min_operation(left: u32, right: u32) -> *mut CppOperation;
    fn create_max_operation(left: u32, right: u32) -> *mut CppOperation;
    fn create_neg_operation(operand: u32) -> *mut CppOperation;
    fn create_square_operation(operand: u32) -> *mut CppOperation;
    fn create_sqrt_operation(operand: u32) -> *mut CppOperation;
    fn create_instruction(id: u32, operation: *mut CppOperation) -> *mut CppInstruction;
    fn destroy_operation(operation: *mut CppOperation);
    fn destroy_instruction(instruction: *mut CppInstruction);
}

// Opaque types for C++ objects
#[repr(C)]
pub struct CppJitCompiler {
    _private: [u8; 0],
}

#[repr(C)]
pub struct CppProgram {
    _private: [u8; 0],
}

#[repr(C)]
pub struct CppOperation {
    _private: [u8; 0],
}

#[repr(C)]
pub struct CppInstruction {
    _private: [u8; 0],
}

/// RAII wrapper for C++ JitCompiler
pub struct JitCompilerHandle {
    compiler: *mut CppJitCompiler,
}

impl JitCompilerHandle {
    pub fn new(program: &Program) -> Result<Self, Box<dyn Error>> {
        let cpp_program = convert_program_to_cpp(program)?;

        let compiler = unsafe { create_compiler(cpp_program) };
        if compiler.is_null() {
            unsafe { destroy_cpp_program(cpp_program as *mut _) };
            return Err("Failed to create AsmJit compiler".into());
        }

        unsafe { destroy_cpp_program(cpp_program as *mut _) };

        Ok(JitCompilerHandle { compiler })
    }

    pub fn evaluate(&self, x: f64, y: f64) -> f64 {
        unsafe { evaluate(self.compiler, x, y) }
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

/// Convert Rust Program to C++ Program structure
fn convert_program_to_cpp(program: &Program) -> Result<*const CppProgram, Box<dyn Error>> {
    let mut cpp_instructions: Vec<*mut CppInstruction> = Vec::new();

    // Convert each Rust instruction to C++ instruction
    for instruction in &program.vals {
        let cpp_operation = convert_operation_to_cpp(&instruction.op)?;
        let cpp_instruction = unsafe { create_instruction(instruction.id as u32, cpp_operation) };
        if cpp_instruction.is_null() {
            // Clean up on error
            for instr in &cpp_instructions {
                unsafe { destroy_instruction(*instr) };
            }
            unsafe { destroy_operation(cpp_operation) };
            return Err("Failed to create C++ instruction".into());
        }
        cpp_instructions.push(cpp_instruction);
    }

    // Create C++ Program from instructions
    let cpp_program =
        unsafe { create_cpp_program(cpp_instructions.as_ptr(), cpp_instructions.len()) };

    if cpp_program.is_null() {
        // Clean up on error
        for instr in &cpp_instructions {
            unsafe { destroy_instruction(*instr) };
        }
        return Err("Failed to create C++ program".into());
    }

    Ok(cpp_program)
}

/// Convert Rust OpCode to C++ Operation
fn convert_operation_to_cpp(op: &OpCode) -> Result<*mut CppOperation, Box<dyn Error>> {
    let cpp_op = unsafe {
        match op {
            OpCode::Const(value) => create_constant_operation(*value),
            OpCode::VarX => {
                let var_name = CString::new("x")?;
                create_variable_operation(var_name.as_ptr())
            }
            OpCode::VarY => {
                let var_name = CString::new("y")?;
                create_variable_operation(var_name.as_ptr())
            }
            OpCode::Add(left, right) => create_add_operation(*left as u32, *right as u32),
            OpCode::Sub(left, right) => create_sub_operation(*left as u32, *right as u32),
            OpCode::Mul(left, right) => create_mul_operation(*left as u32, *right as u32),
            OpCode::Min(left, right) => create_min_operation(*left as u32, *right as u32),
            OpCode::Max(left, right) => create_max_operation(*left as u32, *right as u32),
            OpCode::Neg(operand) => create_neg_operation(*operand as u32),
            OpCode::Square(operand) => create_square_operation(*operand as u32),
            OpCode::Sqrt(operand) => create_sqrt_operation(*operand as u32),
        }
    };

    if cpp_op.is_null() {
        return Err(format!("Failed to create C++ operation for {op:?}").into());
    }

    Ok(cpp_op)
}
