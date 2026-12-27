use clap::Parser;

use crate::peripherals::{Console, System};

mod brisc8core;
mod peripherals;

#[derive(Parser, Debug)]
struct Args {
    #[arg(value_name = "Binary Path")]
    prog_path: String,
}

fn main() {
    let args = Args::parse();
    let program = std::fs::read(args.prog_path).unwrap();
    
    println!("Loading Program...");
    let mut core = brisc8core::Brisc8core::new();
    for (index, byte) in program.iter().enumerate() {
        core.set_memory(index as u8, *byte);
    }

    core.set_peripheral(0x00, &Console {});
    let system = System::new();
    core.set_peripheral(0xFF, &system);

    println!("Starting BRISC8 Core...");
    while !system.is_halted() {
        core.do_cycle();
    }
}
