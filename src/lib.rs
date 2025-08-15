pub mod backends;
pub mod parser;

use crate::{
    backends::{EngineRunner, llvm::LLVMEngine, vm::VirtualMachine},
    parser::Program,
};

use clap::ValueEnum;
use std::error::Error;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum BackendType {
    /// Use the Virtual Machine backend.
    Vm,
    /// Use the LLVM JIT backend.
    Llvm,
}

pub enum BackendEngine<'ctx> {
    Vm(VirtualMachine),
    Llvm(LLVMEngine<'ctx>),
}

impl<'ctx> EngineRunner for BackendEngine<'ctx> {
    fn run(&self, program: &Program, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        match self {
            BackendEngine::Vm(vm) => vm.run(program, x, y),
            BackendEngine::Llvm(llvm) => llvm.run(program, x, y),
        }
    }
}

pub fn render(
    size: u32,
    program: &Program,
    engine: &BackendEngine,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut image_buffer: Vec<u8> = vec![0; (size * size) as usize];
    for j in 0..size {
        for i in 0..size {
            let x = (i as f64 / size as f64) * 2.0 - 1.0;
            let y = (j as f64 / size as f64) * 2.0 - 1.0;

            let result = engine.run(program, x, y)?;
            let color = ((result + 1.0) / 2.0 * 255.0).round().clamp(0.0, 255.0) as u8;

            let offset = (j * size + i) as usize;
            image_buffer[offset] = color;
        }
    }
    Ok(image_buffer)
}
