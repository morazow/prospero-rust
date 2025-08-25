pub mod backends;
pub mod parser;

use crate::backends::{EngineRunner, asmjit::AsmJitEngine, llvm::LLVMEngine, vm::VirtualMachine};

use clap::ValueEnum;
use std::error::Error;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum BackendType {
    /// Use the Virtual Machine backend.
    Vm,
    /// Use the LLVM JIT backend.
    Llvm,
    /// Use the AsmJit backend.
    Asmjit,
}

pub enum BackendEngine<'ctx> {
    Vm(VirtualMachine<'ctx>),
    Llvm(LLVMEngine<'ctx>),
    AsmJit(AsmJitEngine),
}

impl<'ctx> EngineRunner for BackendEngine<'ctx> {
    fn run(&self, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        match self {
            BackendEngine::Vm(vm) => vm.run(x, y),
            BackendEngine::Llvm(llvm) => llvm.run(x, y),
            BackendEngine::AsmJit(asmjit) => asmjit.run(x, y),
        }
    }
}

pub fn render(size: u32, engine: &BackendEngine) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut image_buffer: Vec<u8> = vec![0; (size * size) as usize];
    for j in 0..size {
        for i in 0..size {
            let x = (i as f64 / size as f64) * 2.0 - 1.0;
            let y = 1.0 - (j as f64 / size as f64) * 2.0;

            let result = engine.run(x, y)?;
            let color = if result < 0.0 { 255 } else { 0 };

            let offset = (j * size + i) as usize;
            image_buffer[offset] = color;
        }
    }
    Ok(image_buffer)
}
