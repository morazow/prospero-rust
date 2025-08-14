use crate::parser::OpCode;
use crate::parser::Program;
use crate::parser::Value;

use std::collections::HashMap;

pub struct VirtualMachine {
    width: u32,
    height: u32,
    image_buffer: Vec<u8>,
}

impl VirtualMachine {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height * 3) as usize;
        VirtualMachine {
            width,
            height,
            image_buffer: vec![0; size],
        }
    }

    pub fn run(&mut self, program: &Program, x: f64, y: f64) -> f64 {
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
        results[&final_id]
    }

    pub fn render(&mut self, program: &Program) {
        for j in 0..self.height {
            for i in 0..self.width {
                let x = (i as f64 / self.width as f64) * 2.0 - 1.0;
                let y = (j as f64 / self.height as f64) * 2.0 - 1.0;

                let result = self.run(program, x, y);
                let color = ((result + 1.0) / 2.0 * 255.0).round().clamp(0.0, 255.0) as u8;

                let offset = ((j * self.width + i) * 3) as usize;
                self.image_buffer[offset] = color;
                self.image_buffer[offset + 1] = color;
                self.image_buffer[offset + 2] = color;
            }
        }
    }

    pub fn get_ppm(&self) -> Vec<u8> {
        let header = format!(
            "P6
{} {}
255
",
            self.width, self.height
        );
        let mut ppm = header.into_bytes();
        ppm.extend(&self.image_buffer);
        ppm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn test_vm_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let mut vm = VirtualMachine::new(10, 10);
        let result = vm.run(&program, 0.0, 0.0);
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_render_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let mut vm = VirtualMachine::new(2, 2);
        vm.render(&program);
        let ppm = vm.get_ppm();
        // 0.5 -> 0.75 * 255 = 191.25 -> 191
        let expected_color = 191;
        assert_eq!(ppm[11], expected_color);
        assert_eq!(ppm[12], expected_color);
        assert_eq!(ppm[13], expected_color);
    }
}
