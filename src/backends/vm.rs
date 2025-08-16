use crate::backends::EngineRunner;
use crate::parser::OpCode;
use crate::parser::Program;
use crate::parser::Value;

use std::collections::HashMap;
use std::error::Error;

pub struct VirtualMachine {}

impl VirtualMachine {
    pub fn new() -> Self {
        VirtualMachine {}
    }
}

impl Default for VirtualMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineRunner for VirtualMachine {
    fn run(&self, program: &Program, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        let mut results: HashMap<Value, f64> = HashMap::new();
        let mut final_id = 0;

        for val in &program.vals {
            let result = match val.op {
                OpCode::Const(c) => c,
                OpCode::VarX => x,
                OpCode::VarY => y,
                OpCode::Add(r1, r2) => results[&r1] + results[&r2],
                OpCode::Sub(r1, r2) => results[&r1] - results[&r2],
                OpCode::Mul(r1, r2) => results[&r1] * results[&r2],
                OpCode::Min(r1, r2) => results[&r1].min(results[&r2]),
                OpCode::Max(r1, r2) => results[&r1].max(results[&r2]),
                OpCode::Neg(r) => -results[&r],
                OpCode::Square(r) => results[&r] * results[&r],
                OpCode::Sqrt(r) => results[&r].sqrt(),
            };
            results.insert(val.id, result);
            final_id = val.id;
        }
        Ok(results[&final_id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BackendEngine, parser::parse, render};

    #[test]
    fn test_vm_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let vm = VirtualMachine::new();
        let result = vm.run(&program, 0.0, 0.0).unwrap();
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_render_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let ppm = render(2, &program, &BackendEngine::Vm(VirtualMachine::default())).unwrap();
        let expected_color = 0;
        assert_eq!(ppm[3], expected_color);
    }

    #[test]
    fn test_render_negative_value() {
        let code = "_0 const -0.5\n";
        let program = parse(code).unwrap();
        let ppm = render(2, &program, &BackendEngine::Vm(VirtualMachine::default())).unwrap();
        let expected_color = 255;
        assert_eq!(ppm[3], expected_color);
    }
}
