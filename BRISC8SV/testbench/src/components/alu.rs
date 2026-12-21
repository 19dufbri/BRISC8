use marlin::verilog::prelude::*;

#[verilog(src = "../rtl/brisc8_cpu/alu.sv", name = "alu")]
pub struct Alu;
