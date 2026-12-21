use brisc8sv::components::brisc8_cpu::Brisc8Cpu;
use marlin::verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions};
use std::path::Path;
use snafu::{ResultExt, Whatever};
use test_case::{test_case};

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("build"),
        &[
            "../rtl/brisc8_cpu/main_bus_src.sv".as_ref(),
            "./sv/brisc8_cpu/brisc8_cpu_tb.sv".as_ref(),
            "../rtl/brisc8_cpu/brisc8_cpu.sv".as_ref(),
            "../rtl/brisc8_cpu/register_file.sv".as_ref(),
            "../rtl/brisc8_cpu/register8.sv".as_ref(),
            "../rtl/brisc8_cpu/alu.sv".as_ref(),
            "../rtl/brisc8_cpu/control.sv".as_ref(),
        ],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

#[test]
#[snafu::report]
fn reset_and_fetch() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    cpu.reset = 0;
    cpu.clock = 0;
    cpu.data_bus_in = 0x00;
    cpu.eval();

    cpu.reset = 1;
    cpu.clock = 1;
    cpu.eval();
    
    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, 0x00);
    assert_eq!(cpu.dbg_reg_state_3, 0x00);
    assert_eq!(cpu.dbg_ctl_pc_inc, 0);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.reset = 0;
    cpu.clock = 0;
    cpu.eval();
   
    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, 0x00);
    assert_eq!(cpu.dbg_reg_state_3, 0x00);
    assert_eq!(cpu.dbg_ctl_pc_inc, 1);
    assert_eq!(cpu.bus_ctl_rw, 1);

    // ADD r0, r0 - harmless for test
    cpu.data_bus_in = 0x80;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, 0x80);
    assert_eq!(cpu.dbg_reg_state_3, 0x01);
    assert_eq!(cpu.dbg_ctl_pc_inc, 0);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, 0x80);
    assert_eq!(cpu.dbg_reg_state_3, 0x01);
    assert_eq!(cpu.dbg_ctl_pc_inc, 0);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, 0x01);
    assert_eq!(cpu.dbg_instruction, 0x80);
    assert_eq!(cpu.dbg_reg_state_3, 0x01);
    assert_eq!(cpu.dbg_ctl_pc_inc, 1);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, 0x01);
    assert_eq!(cpu.dbg_instruction, 0x80);
    assert_eq!(cpu.dbg_reg_state_3, 0x01);
    assert_eq!(cpu.dbg_ctl_pc_inc, 1);
    assert_eq!(cpu.bus_ctl_rw, 1);

    // NAND r1, r1 - Harmless
    cpu.data_bus_in = 0x95;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, 0x95);
    assert_eq!(cpu.dbg_reg_state_3, 0x02);
    assert_eq!(cpu.dbg_ctl_pc_inc, 0);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, 0x95);
    assert_eq!(cpu.dbg_reg_state_3, 0x02);
    assert_eq!(cpu.dbg_ctl_pc_inc, 0);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, 0x95);
    assert_eq!(cpu.dbg_reg_state_3, 0x02);
    assert_eq!(cpu.dbg_ctl_pc_inc, 1);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.data_bus_in = 0xAF;
    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, 0x95);
    assert_eq!(cpu.dbg_reg_state_3, 0x02);
    assert_eq!(cpu.dbg_ctl_pc_inc, 1);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, 0xAF);
    assert_eq!(cpu.dbg_reg_state_3, 0x03);

    Ok(())
}

//#[test_matrix(0..=256, 0..=2)]
#[test_case(0xFA, 0x0)]
#[test_case(0x0F, 0x1)]
#[test_case(0xF0, 0x2)]
#[test_case(0x00, 0x0)]
#[test_case(0xFF, 0x1)]
fn load_data(data: u8, reg: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;

    let lo_data = sign_extend4(data);
    let hi_data = (data & 0xF0) >> 4;

    let lil_instruction = 0x00 | ((lo_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (lo_data & 0x3);
    let lih_instruction = 0x40 | ((hi_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (hi_data & 0x3);

    // Reset
    cpu.reset = 0;
    cpu.clock = 0;
    cpu.data_bus_in = 0x00;
    cpu.eval();

    cpu.reset = 1;
    cpu.clock = 1;
    cpu.eval();
    cpu.reset = 0;
    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, 0x00);
    assert_eq!(cpu.address_out, 0x00);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_reg(&cpu, 0x00, reg);

    // Instructions
    cpu.data_bus_in = lil_instruction;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, lil_instruction);
    assert_reg(&cpu, 0x00, reg);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, lil_instruction);
    assert_reg(&cpu, 0x00, reg);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, lil_instruction);
    assert_eq!(cpu.address_out, 0x01);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_reg(&cpu, lo_data, reg);

    cpu.data_bus_in = lih_instruction;
    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, lil_instruction);
    assert_eq!(cpu.address_out, 0x01);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_reg(&cpu, lo_data, reg);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, lih_instruction);
    assert_reg(&cpu, lo_data, reg);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, lih_instruction);
    assert_reg(&cpu, lo_data, reg);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, lih_instruction);
    assert_eq!(cpu.address_out, 0x02);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_reg(&cpu, data, reg);

    return Ok(());

}

fn assert_reg(cpu: &Brisc8Cpu, data: u8, reg: u8){
    match reg {
        0b00 => assert_eq!(cpu.dbg_reg_state_0, data, "R0 Expected 0x{:2X}, got 0x{:2X}", data, cpu.dbg_reg_state_0),
        0b01 => assert_eq!(cpu.dbg_reg_state_1, data, "R1 Expected 0x{:2X}, got 0x{:2X}", data, cpu.dbg_reg_state_1),
        0b10 => assert_eq!(cpu.dbg_reg_state_2, data, "R2 Expected 0x{:2X}, got 0x{:2X}", data, cpu.dbg_reg_state_2),
        0b11 => assert_eq!(cpu.dbg_reg_state_3, data, "R3 Expected 0x{:2X}, got 0x{:2X}", data, cpu.dbg_reg_state_3),
        _ => panic!()
    };
}

fn sign_extend4(data: u8) -> u8 {
    let sign = data & 0x08;
    (sign << 4) | (sign << 3) | (sign << 2) | (sign << 1) | (data & 0x0F)
}