use crate::parser::{OpCode, Program, Value};
use inkwell::FloatPredicate;
use inkwell::OptimizationLevel;
use inkwell::context::Context;
use inkwell::execution_engine::ExecutionEngine;
use inkwell::module::Module;
use inkwell::targets::{InitializationConfig, Target};
use inkwell::values::{FloatValue, FunctionValue};
use std::collections::HashMap;
use std::error::Error;

pub struct LLVMEngine<'ctx> {
    width: u32,
    height: u32,
    image_buffer: Vec<u8>,
    context: &'ctx Context,
    module: Module<'ctx>,
    execution_engine: ExecutionEngine<'ctx>,
}

const FUNCTION_NAME: &str = "compute";

impl<'ctx> LLVMEngine<'ctx> {
    pub fn new(width: u32, height: u32, context: &'ctx Context) -> Result<Self, Box<dyn Error>> {
        let size = (width * height * 3) as usize;
        let module = context.create_module("prospero");

        Target::initialize_all(&InitializationConfig::default());

        let execution_engine = module
            .create_jit_execution_engine(OptimizationLevel::Default)
            .map_err(|e| format!("Could not create execution engine: {e:?}"))?;

        Ok(LLVMEngine {
            width,
            height,
            image_buffer: vec![0; size],
            context,
            module,
            execution_engine,
        })
    }

    fn compile_program(
        &mut self,
        program: &Program,
    ) -> Result<FunctionValue<'ctx>, Box<dyn Error>> {
        let f64_type = self.context.f64_type();
        let fn_type = f64_type.fn_type(&[f64_type.into(), f64_type.into()], false);
        let function = self.module.add_function(FUNCTION_NAME, fn_type, None);

        let basic_block = self.context.append_basic_block(function, "entry");
        let builder = self.context.create_builder();
        builder.position_at_end(basic_block);

        let x_param = function.get_nth_param(0).unwrap().into_float_value();
        let y_param = function.get_nth_param(1).unwrap().into_float_value();

        let mut value_map: HashMap<Value, FloatValue> = HashMap::new();
        let mut last_value = f64_type.const_float(0.0);

        for instruction in &program.vals {
            let value = match instruction.op {
                OpCode::Const(c) => f64_type.const_float(c),
                OpCode::VarX => x_param,
                OpCode::VarY => y_param,
                OpCode::Add(a, b) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let val_b = value_map
                        .get(&b)
                        .ok_or(format!("Undefined value reference: _{b:x}"))?;
                    builder.build_float_add(*val_a, *val_b, "add")?
                }
                OpCode::Sub(a, b) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let val_b = value_map
                        .get(&b)
                        .ok_or(format!("Undefined value reference: _{b:x}"))?;
                    builder.build_float_sub(*val_a, *val_b, "sub")?
                }
                OpCode::Mul(a, b) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let val_b = value_map
                        .get(&b)
                        .ok_or(format!("Undefined value reference: _{b:x}"))?;
                    builder.build_float_mul(*val_a, *val_b, "mul")?
                }
                OpCode::Min(a, b) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let val_b = value_map
                        .get(&b)
                        .ok_or(format!("Undefined value reference: _{b:x}"))?;
                    let cmp =
                        builder.build_float_compare(FloatPredicate::OLT, *val_a, *val_b, "cmp")?;
                    builder
                        .build_select(cmp, *val_a, *val_b, "min")?
                        .into_float_value()
                }
                OpCode::Max(a, b) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let val_b = value_map
                        .get(&b)
                        .ok_or(format!("Undefined value reference: _{b:x}"))?;
                    let cmp =
                        builder.build_float_compare(FloatPredicate::OGT, *val_a, *val_b, "cmp")?;
                    builder
                        .build_select(cmp, *val_a, *val_b, "max")?
                        .into_float_value()
                }
                OpCode::Neg(a) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    builder.build_float_neg(*val_a, "neg")?
                }
                OpCode::Square(a) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    builder.build_float_mul(*val_a, *val_a, "square")?
                }
                OpCode::Sqrt(a) => {
                    let val_a = value_map
                        .get(&a)
                        .ok_or(format!("Undefined value reference: _{a:x}"))?;
                    let sqrt_fn = self.get_or_declare_sqrt_intrinsic()?;
                    builder
                        .build_call(sqrt_fn, &[(*val_a).into()], "sqrt")?
                        .try_as_basic_value()
                        .left()
                        .unwrap()
                        .into_float_value()
                }
            };

            value_map.insert(instruction.id, value);
            last_value = value;
        }

        builder.build_return(Some(&last_value))?;

        if function.verify(true) {
            Ok(function)
        } else {
            Err("Function verification failed".into())
        }
    }

    fn get_or_declare_sqrt_intrinsic(&self) -> Result<FunctionValue<'ctx>, Box<dyn Error>> {
        let f64_type = self.context.f64_type();
        match self.module.get_function("llvm.sqrt.f64") {
            Some(func) => Ok(func),
            None => {
                let fn_type = f64_type.fn_type(&[f64_type.into()], false);
                Ok(self.module.add_function("llvm.sqrt.f64", fn_type, None))
            }
        }
    }

    pub fn run(
        &self,
        _function: FunctionValue<'ctx>,
        x: f64,
        y: f64,
    ) -> Result<f64, Box<dyn Error>> {
        unsafe {
            let compiled_fn: extern "C" fn(f64, f64) -> f64 = std::mem::transmute(
                self.execution_engine
                    .get_function_address(FUNCTION_NAME)
                    .map_err(|e| format!("Could not get function address: {e:?}"))?,
            );
            Ok(compiled_fn(x, y))
        }
    }

    pub fn render(&mut self, program: &Program) -> Result<(), Box<dyn Error>> {
        let compiled_fn = self.compile_program(program)?;

        for j in 0..self.height {
            for i in 0..self.width {
                let x = (i as f64 / self.width as f64) * 2.0 - 1.0;
                let y = (j as f64 / self.height as f64) * 2.0 - 1.0;

                let result = self.run(compiled_fn, x, y)?;
                let color = ((result + 1.0) / 2.0 * 255.0).round().clamp(0.0, 255.0) as u8;

                let offset = ((j * self.width + i) * 3) as usize;
                self.image_buffer[offset] = color;
                self.image_buffer[offset + 1] = color;
                self.image_buffer[offset + 2] = color;
            }
        }

        Ok(())
    }

    pub fn get_ppm(&self) -> Vec<u8> {
        let header = format!("P6\n{} {}\n255\n", self.width, self.height);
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
    fn test_llvm_simple_const() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 0.0, 0.0).unwrap();
        assert!((result - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_variables() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = "_0 var-x\n_1 var-y\n_2 add _0 _1\n";
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 0.3, 0.7).unwrap();
        assert!((result - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_arithmetic_operations() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = r#"
_0 const 10.0
_1 const 3.0
_2 add _0 _1
_3 sub _0 _1
_4 mul _2 _3
"#;
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 0.0, 0.0).unwrap();
        assert!((result - 91.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_min_max() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = r#"
_0 const 5.0
_1 const 3.0
_2 min _0 _1
_3 max _0 _1
_4 add _2 _3
"#;
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 0.0, 0.0).unwrap();
        assert!((result - 8.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_neg_square_sqrt() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = r#"
_0 const 9.0
_1 sqrt _0
_2 square _1
_3 neg _2
"#;
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 0.0, 0.0).unwrap();
        assert!((result + 9.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_render_simple() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();

        engine.render(&program).unwrap();
        let ppm = engine.get_ppm();

        let expected_color = 191;
        assert_eq!(ppm[11], expected_color);
        assert_eq!(ppm[12], expected_color);
        assert_eq!(ppm[13], expected_color);
    }

    #[test]
    fn test_llvm_vs_vm_consistency() {
        use crate::vm::VirtualMachine;

        let context = Context::create();
        let mut llvm_engine = LLVMEngine::new(4, 4, &context).unwrap();
        let mut vm = VirtualMachine::new(4, 4);

        let code = r#"
_0 var-x
_1 var-y
_2 add _0 _1
_3 const 1
_4 sub _2 _3
"#;
        let program = parse(code).unwrap();

        llvm_engine.render(&program).unwrap();
        vm.render(&program);

        let llvm_ppm = llvm_engine.get_ppm();
        let vm_ppm = vm.get_ppm();

        assert_eq!(llvm_ppm.len(), vm_ppm.len());
        assert_eq!(llvm_ppm, vm_ppm);
    }

    #[test]
    fn test_llvm_complex_expression() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = r#"
_0 var-x
_1 var-y
_2 square _0
_3 square _1
_4 add _2 _3
_5 sqrt _4
"#;
        let program = parse(code).unwrap();

        let function = engine.compile_program(&program).unwrap();
        let result = engine.run(function, 3.0, 4.0).unwrap();
        assert!((result - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_error_undefined_reference() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(2, 2, &context).unwrap();
        let code = "_0 add _1 _2\n";
        let program = parse(code).unwrap();

        let result = engine.compile_program(&program);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Undefined value reference")
        );
    }
}
