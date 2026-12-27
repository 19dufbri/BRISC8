use std::fs;
use std::io::{BufWriter, Write};
use std::{fs::File, io::BufReader};

use brisc8asm::assemble;
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(value_name = "Assembly file")]
    input_file: String,
    #[arg(value_name = "Binary file")]
    output_file: String,
    #[arg(long, value_name = "Optional padded hex file")]
    hex_file: Option<String>,
}

fn main() {
    let args = Args::parse();
    let file = File::open(args.input_file).unwrap();
    let reader = BufReader::new(file);

    let (result, size) = assemble(reader);

    let file = File::create(args.output_file).unwrap();
    let mut writer = BufWriter::new(file);
    writer.write_all(&result).unwrap();

    if let Some(hex_file) = args.hex_file {
        let hex_result= result.map(|x| format!("{x:02X}")).join("\n");
        fs::write(hex_file, hex_result).unwrap();
    }

    println!("Done! Program is {size} bytes, {:.02}% of memory", size as f64 / 2.56f64);
}
