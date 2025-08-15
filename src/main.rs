use clap::Parser;
use inkwell::context::Context;
use prospero::BackendEngine;
use prospero::BackendType;
use prospero::backends::llvm::LLVMEngine;
use prospero::backends::vm::VirtualMachine;
use prospero::parser::parse;
use prospero::render;
use std::error::Error;
use std::fs;
use std::io::Write;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The backend to use for rendering.
    #[arg(short, long, value_enum, default_value_t = BackendType::Vm)]
    backend: BackendType,

    /// The size of the output image.
    #[arg(short, long, default_value_t = 512)]
    size: u32,

    /// The input file in .vm format.
    input_path: String,

    /// The output file in .ppm format.
    output_path: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let code = fs::read_to_string(cli.input_path)?;
    let program = parse(&code).map_err(|e| e.to_string())?;
    let size = cli.size;

    let context = Context::create(); // to make borrow checker happy for now
    let backend_engine = match cli.backend {
        BackendType::Vm => BackendEngine::Vm(VirtualMachine::new()),
        BackendType::Llvm => {
            let mut llvm_engine = LLVMEngine::new(&context)?;
            llvm_engine.compile_program(&program)?;
            BackendEngine::Llvm(llvm_engine)
        }
    };

    let image_buffer = render(size, &program, &backend_engine).unwrap();

    let file = std::fs::File::create(cli.output_path).unwrap();
    let mut file = std::io::BufWriter::new(file);
    write!(file, "P5\n{size} {size}\n255\n").unwrap();
    file.write_all(&image_buffer).unwrap();

    Ok(())
}
