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
    reset_cpu(&mut cpu);

    let lo_data = sign_extend4(data);
    let hi_data = (data & 0xF0) >> 4;

    let lil_instruction = 0x00 | ((lo_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (lo_data & 0x3);
    let lih_instruction = 0x40 | ((hi_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (hi_data & 0x3);

    // Instructions
    run_basic_instruction(&mut cpu, lil_instruction);
    assert_reg(&cpu, lo_data, reg);

    run_basic_instruction(&mut cpu, lih_instruction);
    assert_reg(&cpu, data, reg);

    return Ok(());

}

#[test_case(0x10, 0x25, 0x35)]
#[test_case(0x00, 0xFF, 0xFF)]
#[test_case(0x01, 0xFF, 0x00)]
#[test_case(0xFE, 0x01, 0xFF)]
fn add(data0: u8, data1: u8, result: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, data0, 0x0);
    lir(&mut cpu, data1, 0x1);

    // ADD r0, r1
    let add_instruction = 0x81;
    run_basic_instruction(&mut cpu, add_instruction);
    assert_reg(&cpu, result, 0x0);

    Ok(())
}

#[test_case(0b0000_0000, 0b0000_0000, 0b1111_1111)]
#[test_case(0b1111_0000, 0b1111_0000, 0b0000_1111)]
#[test_case(0b1010_1001, 0b0110_0101, 0b1101_1110)]
fn nand(data0: u8, data1: u8, result: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, data0, 0x0);
    lir(&mut cpu, data1, 0x1);

    // NAND r0, r1
    let add_instruction = 0x91;
    run_basic_instruction(&mut cpu, add_instruction);
    assert_reg(&cpu, result, 0x0);

    Ok(())
}

#[test_case(0x80, 0xAB)]
#[test_case(0x30, 0x00)]
#[test_case(0xFF, 0xFF)]
#[test_case(0x00, 0x0F)]
#[test_case(0xAC, 0xF0)]
fn mem_read(addr: u8, data: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, addr, 0x0);

    // LOA r1, r0
    let loa_instruction = 0xC4;

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);

    cpu.data_bus_in = loa_instruction;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.data_bus_in = data;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);
    assert_reg(&cpu, data, 0x1);

    Ok(())
}

#[test_case(0x80, 0xAB)]
#[test_case(0x30, 0x00)]
#[test_case(0xFF, 0xFF)]
#[test_case(0x00, 0x0F)]
#[test_case(0xAC, 0xF0)]
fn mem_write(addr: u8, data: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, addr, 0x0);
    lir(&mut cpu, data, 0x1);

    // STO r1, r0
    let sto_instruction = 0xD4;

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);

    cpu.data_bus_in = sto_instruction;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.data_bus_out, data);
    assert_eq!(cpu.bus_ctl_rw, 0);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.data_bus_out, data);
    assert_eq!(cpu.bus_ctl_rw, 0);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.data_bus_in = data;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);
    assert_reg(&cpu, data, 0x1);

    Ok(())
}

#[test_case(0x80, 0xAB)]
#[test_case(0x30, 0x00)]
#[test_case(0xFF, 0xFF)]
#[test_case(0x00, 0x0F)]
#[test_case(0xAC, 0xF0)]
fn io_read(addr: u8, data: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, addr, 0x0);

    // IOR r1, r0
    let loa_instruction = 0xA4;

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);

    cpu.data_bus_in = loa_instruction;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 1);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 1);

    cpu.data_bus_in = data;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, loa_instruction);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);
    assert_reg(&cpu, data, 0x1);

    Ok(())
}

#[test_case(0x80, 0xAB)]
#[test_case(0x30, 0x00)]
#[test_case(0xFF, 0xFF)]
#[test_case(0x00, 0x0F)]
#[test_case(0xAC, 0xF0)]
fn io_write(addr: u8, data: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut cpu = runtime.create_model_simple::<Brisc8Cpu>().whatever_context("Failed to construct model.")?;
    reset_cpu(&mut cpu);
    
    lir(&mut cpu, addr, 0x0);
    lir(&mut cpu, data, 0x1);

    // STO r1, r0
    let sto_instruction = 0xB4;

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);

    cpu.data_bus_in = sto_instruction;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.data_bus_out, data);
    assert_eq!(cpu.bus_ctl_rw, 0);
    assert_eq!(cpu.bus_ctl_io, 1);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, addr);
    assert_eq!(cpu.data_bus_out, data);
    assert_eq!(cpu.bus_ctl_rw, 0);
    assert_eq!(cpu.bus_ctl_io, 1);

    cpu.data_bus_in = data;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, sto_instruction);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);
    assert_reg(&cpu, data, 0x1);

    Ok(())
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

fn reset_cpu(cpu: &mut Brisc8Cpu) {
    cpu.reset = 0;
    cpu.clock = 0;
    cpu.data_bus_in = 0x00;
    cpu.eval();

    cpu.reset = 1;
    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, 0x00);
    assert_eq!(cpu.address_out, 0x00);
    assert_eq!(cpu.bus_ctl_rw, 1);

    cpu.reset = 0;
}

fn run_basic_instruction(cpu: &mut Brisc8Cpu, instruction: u8) {
    // preconditions    
    assert_eq!(cpu.clock, 1);
    assert_eq!(cpu.reset, 0);
    assert_eq!(cpu.dbg_phase, 0);

    // sanity checks
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);

    cpu.clock = 1;
    cpu.data_bus_in = instruction;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, instruction);

    cpu.clock = 0;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 1);
    assert_eq!(cpu.dbg_instruction, instruction);

    cpu.clock = 1;
    cpu.eval();

    assert_eq!(cpu.dbg_phase, 0);
    assert_eq!(cpu.dbg_instruction, instruction);
    assert_eq!(cpu.address_out, cpu.dbg_reg_state_3);
    assert_eq!(cpu.bus_ctl_rw, 1);
    assert_eq!(cpu.bus_ctl_io, 0);
}

fn lir(cpu: &mut Brisc8Cpu, data: u8, reg: u8) {
    let lo_data = sign_extend4(data);
    let hi_data = (data & 0xF0) >> 4;

    let lil_instruction = 0x00 | ((lo_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (lo_data & 0x3);
    let lih_instruction = 0x40 | ((hi_data & 0x0C) << 2) | ((reg & 0x3) << 2) | (hi_data & 0x3);

    run_basic_instruction(cpu, lil_instruction);
    assert_reg(cpu, lo_data, reg);
    run_basic_instruction(cpu, lih_instruction);
    assert_reg(cpu, data, reg);
}