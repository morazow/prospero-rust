use clap::{Parser, ValueEnum};
use inkwell::context::Context;
use prospero::backends::llvm::LLVMEngine;
use prospero::backends::vm::VirtualMachine;
use prospero::parser::parse;
use std::error::Error;
use std::fs;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The backend to use for rendering.
    #[arg(short, long, value_enum, default_value_t = Backend::Vm)]
    backend: Backend,

    /// The input file in .vm format.
    input_path: String,

    /// The output file in .ppm format.
    output_path: String,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Backend {
    /// Use the Virtual Machine backend.
    Vm,
    /// Use the LLVM JIT backend.
    Llvm,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let code = fs::read_to_string(cli.input_path)?;
    let program = parse(&code).map_err(|e| e.to_string())?;

    let ppm_data = match cli.backend {
        Backend::Vm => {
            let mut vm = VirtualMachine::new(1024, 1024);
            vm.render(&program);
            vm.get_ppm()
        }
        Backend::Llvm => {
            let context = Context::create();
            let mut engine = LLVMEngine::new(1024, 1024, &context)?;
            engine.render(&program)?;
            engine.get_ppm()
        }
    };

    fs::write(cli.output_path, ppm_data)?;

    Ok(())
}
