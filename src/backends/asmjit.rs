use std::error::Error;

use crate::{
    backends::{EngineRunner, asmjit_ffi::JitCompilerHandle},
    parser::Program,
};

/// High-level AsmJit engine that wraps the low-level FFI
pub struct AsmJitEngine {
    compiler: JitCompilerHandle,
}

impl AsmJitEngine {
    pub fn new(program: &Program) -> Result<Self, Box<dyn Error>> {
        let compiler = JitCompilerHandle::new(program)?;
        Ok(AsmJitEngine { compiler })
    }
}

impl EngineRunner for AsmJitEngine {
    fn run(&self, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        let result = self.compiler.evaluate(x, y);
        Ok(result)
    }
}

// pub struct AsmJitEngine<'ctx> {
//     program: &'ctx Program,
// }

// impl<'ctx> AsmJitEngine<'ctx> {
//     pub fn new(program: &'ctx Program) -> Self {
//         AsmJitEngine { program }
//     }
// }

// impl EngineRunner for AsmJitEngine<'_> {
//     fn run(&self, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
//         //
//         Ok(0.0)
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BackendEngine, parser::parse, render};

    #[test]
    fn test_asmjit_simple_const() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let result = engine.run(0.0, 0.0).unwrap();
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_asmjit_variables() {
        // x + y
        let code = "_0 var-x\n_1 var-y\n_2 add _0 _1\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let result = engine.run(2.0, 3.0).unwrap();
        assert_eq!(result, 5.0);
    }

    #[test]
    fn test_asmjit_arithmetic() {
        // (10 - 3) * 2 = 14
        let code = "_0 const 10.0\n_1 const 3.0\n_2 sub _0 _1\n_3 const 2.0\n_4 mul _2 _3\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let result = engine.run(0.0, 0.0).unwrap();
        assert_eq!(result, 14.0);
    }

    #[test]
    fn test_asmjit_functions() {
        let code = "_0 const 16.0\n_1 sqrt _0\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let result = engine.run(0.0, 0.0).unwrap();
        assert_eq!(result, 4.0);
    }

    #[test]
    fn test_asmjit_complex_expression() {
        // x + y - 1
        let code = "_0 var-x\n_1 var-y\n_2 add _0 _1\n_3 const 1.0\n_4 sub _2 _3\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();

        let result1 = engine.run(1.0, 2.0).unwrap();
        assert_eq!(result1, 2.0); // 1 + 2 - 1 = 2

        let result2 = engine.run(0.5, 0.2).unwrap();
        assert_eq!(result2, -0.3); // 0.5 + 0.2 - 1 = -0.3
    }

    #[test]
    fn test_asmjit_render_negative() {
        let code = "_0 const -0.5\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let backend = BackendEngine::AsmJit(engine);
        let ppm = render(2, &backend).unwrap();
        let expected_color = 255; // negative value should be white
        assert_eq!(ppm[0], expected_color);
    }

    #[test]
    fn test_asmjit_render_positive() {
        let code = "_0 const 1.5\n";
        let program = parse(code).unwrap();
        let engine = AsmJitEngine::new(&program).unwrap();
        let backend = BackendEngine::AsmJit(engine);
        let ppm = render(2, &backend).unwrap();
        let expected_color = 0; // positive value should be black
        assert_eq!(ppm[0], expected_color);
    }
}
