use prospero::parser::parse;
use prospero::vm::VirtualMachine;
use std::env;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <input.vm> <output.ppm>", args[0]);
        std::process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    let code = fs::read_to_string(input_path)?;
    let program = parse(&code).map_err(|e| e.to_string())?;

    let mut vm = VirtualMachine::new(1024, 1024);
    vm.render(&program);

    let ppm_data = vm.get_ppm();
    fs::write(output_path, ppm_data)?;

    Ok(())
}
