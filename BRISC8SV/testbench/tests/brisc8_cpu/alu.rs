use marlin::verilog::prelude::*;
use marlin::verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions};
use snafu::Whatever;
use std::path::Path;
use snafu::ResultExt;

#[verilog(src = "../rtl/brisc8_cpu/alu.sv", name = "alu")]
pub struct Alu;

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("target/build"),
        &[
            "../rtl/brisc8_cpu/alu.sv".as_ref(),
        ],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

#[test]
#[snafu::report]
fn load_imm_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut alu = runtime.create_model_simple::<Alu>().unwrap();

    alu.ctl_load_immediate = 1;
    alu.ctl_immediate_hilo = 0;

    // Sign extend
    alu.reg_a_input = 0x00;
    alu.ctl_immediate = 0x0F;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0xFF);
    alu.reg_a_input = 0x00;
    alu.ctl_immediate = 0x07;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0x07);

    // Overwrite top
    alu.reg_a_input = 0xAC;
    alu.ctl_immediate = 0x0F;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0xFF);
    alu.reg_a_input = 0xAC;
    alu.ctl_immediate = 0x06;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0x06);
    alu.reg_a_input = 0xAC;
    alu.ctl_immediate = 0x0B;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0xFB);

    alu.ctl_load_immediate = 1;
    alu.ctl_immediate_hilo = 1;

    alu.reg_a_input = 0x00;
    alu.ctl_immediate = 0x07;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0x70);
    alu.reg_a_input = 0x45;
    alu.ctl_immediate = 0x07;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0x75);

    Ok(())
}

#[test]
#[snafu::report]
fn add_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut alu = runtime.create_model_simple::<Alu>().unwrap();

    alu.ctl_operation_type = 0;

    // standard
    alu.reg_a_input = 25;
    alu.reg_b_input = 25;
    alu.eval();
    assert_eq!(alu.alu_data_out, 50);

    // negatives
    alu.reg_a_input = -1i8 as u8;
    alu.reg_b_input = 65;
    alu.eval();
    assert_eq!(alu.alu_data_out, 64);

    // overflow
    alu.reg_a_input = 200;
    alu.reg_b_input = 60;
    alu.eval();
    assert_eq!(alu.alu_data_out, 4);

    Ok(())
}

#[test]
#[snafu::report]
fn nand_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut alu = runtime.create_model_simple::<Alu>().unwrap();

    alu.ctl_operation_type = 1;

    // standard
    alu.reg_a_input = 0b0000_0000;
    alu.reg_b_input = 0b0000_0000;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0b1111_1111);
    alu.reg_a_input = 0b1010_1010;
    alu.reg_b_input = 0b0101_0101;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0b1111_1111);
    alu.reg_a_input = 0b1101_0010;
    alu.reg_b_input = 0b1011_0100;
    alu.eval();
    assert_eq!(alu.alu_data_out, 0b0110_1111);

    Ok(())
}
