use crate::backends::EngineRunner;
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
    context: &'ctx Context,
    module: Module<'ctx>,
    execution_engine: ExecutionEngine<'ctx>,
}

const FUNCTION_NAME: &str = "compute";

impl<'ctx> LLVMEngine<'ctx> {
    pub fn new(context: &'ctx Context) -> Result<Self, Box<dyn Error>> {
        let module = context.create_module("prospero");

        Target::initialize_all(&InitializationConfig::default());

        let execution_engine = module
            .create_jit_execution_engine(OptimizationLevel::Default)
            .map_err(|e| format!("Could not create execution engine: {e:?}"))?;

        Ok(LLVMEngine {
            context,
            module,
            execution_engine,
        })
    }

    pub fn compile_program(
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
}

impl EngineRunner for LLVMEngine<'_> {
    fn run(&self, _program: &Program, x: f64, y: f64) -> Result<f64, Box<dyn Error>> {
        unsafe {
            let compiled_fn: extern "C" fn(f64, f64) -> f64 = std::mem::transmute(
                self.execution_engine
                    .get_function_address(FUNCTION_NAME)
                    .map_err(|e| format!("Could not get function address: {e:?}"))?,
            );
            Ok(compiled_fn(x, y))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BackendEngine, parser::parse, render};

    #[test]
    fn test_llvm_simple_const() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 0.0, 0.0).unwrap();
        assert!((result - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_variables() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = "_0 var-x\n_1 var-y\n_2 add _0 _1\n";
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 0.3, 0.7).unwrap();
        assert!((result - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_arithmetic_operations() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = r#"
_0 const 10.0
_1 const 3.0
_2 add _0 _1
_3 sub _0 _1
_4 mul _2 _3
"#;
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 0.0, 0.0).unwrap();
        assert!((result - 91.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_min_max() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = r#"
_0 const 5.0
_1 const 3.0
_2 min _0 _1
_3 max _0 _1
_4 add _2 _3
"#;
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 0.0, 0.0).unwrap();
        assert!((result - 8.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_neg_square_sqrt() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = r#"
_0 const 9.0
_1 sqrt _0
_2 square _1
_3 neg _2
"#;
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 0.0, 0.0).unwrap();
        assert!((result + 9.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_render_simple() {
        let code = "_0 const 0.5\n";
        let program = parse(code).unwrap();
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        engine.compile_program(&program).unwrap();

        let ppm = render(2, &program, &BackendEngine::Llvm(engine)).unwrap();

        let expected_color = 0;
        assert_eq!(ppm[3], expected_color);
    }

    #[test]
    fn test_llvm_vs_vm_consistency() {
        use crate::backends::vm::VirtualMachine;

        let context = Context::create();
        let mut llvm_engine = LLVMEngine::new(&context).unwrap();

        let code = r#"
_0 var-x
_1 var-y
_2 add _0 _1
_3 const 1
_4 sub _2 _3
"#;
        let program = parse(code).unwrap();

        llvm_engine.compile_program(&program).unwrap();
        let llvm_ppm = render(4, &program, &BackendEngine::Llvm(llvm_engine)).unwrap();

        let vm_ppm = render(4, &program, &BackendEngine::Vm(VirtualMachine::new())).unwrap();

        assert_eq!(llvm_ppm.len(), vm_ppm.len());
        assert_eq!(llvm_ppm, vm_ppm);
    }

    #[test]
    fn test_llvm_complex_expression() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        let code = r#"
_0 var-x
_1 var-y
_2 square _0
_3 square _1
_4 add _2 _3
_5 sqrt _4
"#;
        let program = parse(code).unwrap();

        engine.compile_program(&program).unwrap();
        let result = engine.run(&program, 3.0, 4.0).unwrap();
        assert!((result - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_llvm_render_negative_value() {
        let code = "_0 const -0.5\n";
        let program = parse(code).unwrap();
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
        engine.compile_program(&program).unwrap();

        let ppm = render(2, &program, &BackendEngine::Llvm(engine)).unwrap();

        let expected_color = 255;
        assert_eq!(ppm[3], expected_color);
    }

    #[test]
    fn test_llvm_error_undefined_reference() {
        let context = Context::create();
        let mut engine = LLVMEngine::new(&context).unwrap();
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
