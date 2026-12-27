use std::{fs::{self, File}, io::Write};

use brisc8bfc::bf_compile;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(value_name = ".bf input file")]
    input_file: String,
    #[arg(short, long, value_name = ".b8b output file", default_value = "a.b8b")]
    output_file: String,
    #[arg(short, long, value_name = "optional .b8a output file")]
    asm_file: Option<String>,
}

fn main() {
    let args = Args::parse();
    let input = std::fs::read_to_string(args.input_file).unwrap();

    let assembly = bf_compile(&input);

    if let Some(asm_file) = args.asm_file {
        fs::write(asm_file, &assembly).unwrap();
    }

    let (result, _) = brisc8asm::assemble(assembly.as_bytes());

    fs::write(args.output_file, result).unwrap();

    println!("Done Compiling!");
}
