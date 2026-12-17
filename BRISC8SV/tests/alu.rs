use brisc8sv::components::alu::Alu;
use marlin::verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions};
use snafu::Whatever;
use std::path::Path;

#[test]
#[snafu::report]
fn load_imm_tests() -> Result<(), Whatever> {
    let runtime = VerilatorRuntime::new(
        Path::new("build"),
        &["src/sv/alu.sv".as_ref()],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    )
    .unwrap();

    let mut regs = runtime.create_model_simple::<Alu>().unwrap();

    regs.ctl_load_immediate = 1;
    regs.ctl_immediate_hilo = 0;

    // Sign extend
    regs.reg_a_input = 0x00;
    regs.ctl_immediate = 0x0F;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0xFF);
    regs.reg_a_input = 0x00;
    regs.ctl_immediate = 0x07;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0x07);

    // Overwrite top
    regs.reg_a_input = 0xAC;
    regs.ctl_immediate = 0x0F;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0xFF);
    regs.reg_a_input = 0xAC;
    regs.ctl_immediate = 0x06;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0x06);
    regs.reg_a_input = 0xAC;
    regs.ctl_immediate = 0x0B;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0xFB);

    regs.ctl_load_immediate = 1;
    regs.ctl_immediate_hilo = 1;

    regs.reg_a_input = 0x00;
    regs.ctl_immediate = 0x07;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0x70);
    regs.reg_a_input = 0x45;
    regs.ctl_immediate = 0x07;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0x75);

    Ok(())
}

#[test]
#[snafu::report]
fn add_tests() -> Result<(), Whatever> {
    let runtime = VerilatorRuntime::new(
        Path::new("build"),
        &["src/sv/alu.sv".as_ref()],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    )
    .unwrap();

    let mut regs = runtime.create_model_simple::<Alu>().unwrap();

    regs.ctl_operation_type = 0;

    // standard
    regs.reg_a_input = 25;
    regs.reg_b_input = 25;
    regs.eval();
    assert_eq!(regs.alu_data_out, 50);

    // negatives
    regs.reg_a_input = -1i8 as u8;
    regs.reg_b_input = 65;
    regs.eval();
    assert_eq!(regs.alu_data_out, 64);

    // overflow
    regs.reg_a_input = 200;
    regs.reg_b_input = 60;
    regs.eval();
    assert_eq!(regs.alu_data_out, 4);

    Ok(())
}

#[test]
#[snafu::report]
fn nand_tests() -> Result<(), Whatever> {
    let runtime = VerilatorRuntime::new(
        Path::new("build"),
        &["src/sv/alu.sv".as_ref()],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    )
    .unwrap();

    let mut regs = runtime.create_model_simple::<Alu>().unwrap();

    regs.ctl_operation_type = 1;

    // standard
    regs.reg_a_input = 0b0000_0000;
    regs.reg_b_input = 0b0000_0000;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0b1111_1111);
    regs.reg_a_input = 0b1010_1010;
    regs.reg_b_input = 0b0101_0101;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0b1111_1111);
    regs.reg_a_input = 0b1101_0010;
    regs.reg_b_input = 0b1011_0100;
    regs.eval();
    assert_eq!(regs.alu_data_out, 0b0110_1111);

    Ok(())
}
