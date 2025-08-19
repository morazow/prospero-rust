pub mod asmjit;
pub mod llvm;
pub mod vm;

use std::error::Error;

// Trait for engine-specific computation
pub trait EngineRunner {
    fn run(&self, x: f64, y: f64) -> Result<f64, Box<dyn Error>>;
}
