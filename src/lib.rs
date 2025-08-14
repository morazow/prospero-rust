use std::collections::HashMap;
use std::fmt;

pub type Value = usize;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum OpCode {
    Const(f64),
    VarX,
    VarY,
    Add(Value, Value),
    Sub(Value, Value),
    Mul(Value, Value),
    Min(Value, Value),
    Max(Value, Value),
    Neg(Value),
    Square(Value),
    Sqrt(Value),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Instruction {
    pub id: Value,
    pub op: OpCode,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub vals: Vec<Instruction>,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    InvalidFormat(String),
    UnknownInstruction(String),
    InvalidArgument(String),
    InvalidValRef(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::InvalidFormat(s) => write!(f, "Invalid instruction format: {}", s),
            ParseError::UnknownInstruction(s) => write!(f, "Unknown instruction: {}", s),
            ParseError::InvalidArgument(s) => write!(f, "Invalid argument: {}", s),
            ParseError::InvalidValRef(s) => write!(f, "Invalid value reference: {}", s),
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_value(s: &str) -> Result<Value, ParseError> {
    if !s.starts_with('_') {
        return Err(ParseError::InvalidValRef(s.to_string()));
    }
    usize::from_str_radix(&s[1..], 16).map_err(|_| ParseError::InvalidValRef(s.to_string()))
}

pub fn parse(input: &str) -> Result<Program, ParseError> {
    let mut vals = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(ParseError::InvalidFormat(line.to_string()));
        }

        let id = parse_value(parts[0])?;
        let op_str = parts[1];

        let op_code = match op_str {
            "const" => {
                if parts.len() != 3 {
                    return Err(ParseError::InvalidFormat(line.to_string()));
                }
                let val = parts[2]
                    .parse()
                    .map_err(|_| ParseError::InvalidArgument(parts[2].to_string()))?;
                OpCode::Const(val)
            }
            "var-x" => OpCode::VarX,
            "var-y" => OpCode::VarY,
            "add" => OpCode::Add(parse_value(parts[2])?, parse_value(parts[3])?),
            "sub" => OpCode::Sub(parse_value(parts[2])?, parse_value(parts[3])?),
            "mul" => OpCode::Mul(parse_value(parts[2])?, parse_value(parts[3])?),
            "min" => OpCode::Min(parse_value(parts[2])?, parse_value(parts[3])?),
            "max" => OpCode::Max(parse_value(parts[2])?, parse_value(parts[3])?),
            "neg" => OpCode::Neg(parse_value(parts[2])?),
            "square" => OpCode::Square(parse_value(parts[2])?),
            "sqrt" => OpCode::Sqrt(parse_value(parts[2])?),
            _ => return Err(ParseError::UnknownInstruction(op_str.to_string())),
        };

        vals.push(Instruction { id, op: op_code });
    }
    Ok(Program { vals })
}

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
                let color = ((result + 1.0) / 2.0 * 255.0).round().max(0.0).min(255.0) as u8;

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

    #[test]
    fn test_parse_simple() {
        let code = "# 1/4th filled in?
_0 var-x
_1 var-y
_2 add _0 _1
_3 const 1
_4 sub _2 _3
";
        let program = parse(code).unwrap();
        assert_eq!(program.vals.len(), 5);
        assert_eq!(
            program.vals[0],
            Instruction {
                id: 0,
                op: OpCode::VarX
            }
        );
        assert_eq!(
            program.vals[1],
            Instruction {
                id: 1,
                op: OpCode::VarY
            }
        );
        assert_eq!(
            program.vals[2],
            Instruction {
                id: 2,
                op: OpCode::Add(0, 1)
            }
        );
        assert_eq!(
            program.vals[3],
            Instruction {
                id: 3,
                op: OpCode::Const(1.0)
            }
        );
        assert_eq!(
            program.vals[4],
            Instruction {
                id: 4,
                op: OpCode::Sub(2, 3)
            }
        );
    }

    #[test]
    fn test_vm_simple() {
        let code = "_0 const 0.5
";
        let program = parse(code).unwrap();
        let mut vm = VirtualMachine::new(10, 10);
        let result = vm.run(&program, 0.0, 0.0);
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_render_simple() {
        let code = "_0 const 0.5
";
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
