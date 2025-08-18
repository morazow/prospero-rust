use crate::backends::EngineRunner;
use crate::parser::OpCode;
use crate::parser::Program;
use crate::parser::Value;

use std::collections::HashMap;
use std::error::Error;

pub struct VirtualMachine<'ctx> {
    program: &'ctx Program,
}

impl<'ctx> VirtualMachine<'ctx> {
    pub fn new(program: &'ctx Program) -> Self {
        VirtualMachine { program }
    }
}

impl EngineRunner for VirtualMachine<'_> {
    fn run(&self, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        let mut results: HashMap<Value, f64> = HashMap::new();
        let mut final_id = 0;

        for val in &self.program.vals {
            let result = match val.op {
                OpCode::Const(c) => c,
                OpCode::VarX => x,
                OpCode::VarY => y,
                OpCode::Add(a, b) => results[&a] + results[&b],
                OpCode::Sub(a, b) => results[&a] - results[&b],
                OpCode::Mul(a, b) => results[&a] * results[&b],
                OpCode::Min(a, b) => results[&a].min(results[&b]),
                OpCode::Max(a, b) => results[&a].max(results[&b]),
                OpCode::Neg(a) => -results[&a],
                OpCode::Square(a) => results[&a] * results[&a],
                OpCode::Sqrt(a) => results[&a].sqrt(),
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
        let vm = VirtualMachine::new(&program);
        let result = vm.run(0.0, 0.0).unwrap();
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_render_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let ppm = render(2, &BackendEngine::Vm(VirtualMachine::new(&program))).unwrap();
        let expected_color = 0;
        assert_eq!(ppm[3], expected_color);
    }

    #[test]
    fn test_render_negative_value() {
        let code = "_0 const -0.5\n";
        let program = parse(code).unwrap();
        let ppm = render(2, &BackendEngine::Vm(VirtualMachine::new(&program))).unwrap();
        let expected_color = 255;
        assert_eq!(ppm[3], expected_color);
    }
}
