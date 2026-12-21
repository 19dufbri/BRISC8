use marlin::verilog::prelude::*;

#[verilog(src = "./sv/brisc8_cpu/register_file_tb.sv", name = "register_file_tb")]
pub struct RegisterFile;
