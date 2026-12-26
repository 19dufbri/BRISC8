use marlin::{verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions}, verilog::prelude::verilog};
use snafu::{ResultExt, Whatever};
use std::path::Path;

#[verilog(src = "./sv/brisc8_cpu/register_file_tb.sv", name = "register_file_tb")]
pub struct RegisterFile;

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("target/build"),
        &[
            "../rtl/brisc8_cpu/brisc8_pkg.sv".as_ref(),
            "./sv/brisc8_cpu/register_file_tb.sv".as_ref(),
        ],
        &[
            "../rtl/brisc8_cpu/".as_ref(),
        ],
        [],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

#[test]
// #[snafu::report]
fn set_value_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut regs = runtime.create_model_simple::<RegisterFile>().unwrap();

    regs.main_bus = 0x55;
    regs.ctl_a_select = 0b00;
    regs.ctl_write_en = 1;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0x55);
    assert_eq!(regs.dbg_reg_state_1, 0x00);
    assert_eq!(regs.dbg_reg_state_2, 0x00);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    regs.main_bus = 0xFF;
    regs.ctl_a_select = 0b01;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0x55);
    assert_eq!(regs.dbg_reg_state_1, 0xFF);
    assert_eq!(regs.dbg_reg_state_2, 0x00);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    regs.main_bus = 0xEF;
    regs.ctl_a_select = 0b10;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0x55);
    assert_eq!(regs.dbg_reg_state_1, 0xFF);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    regs.main_bus = 0xBE;
    regs.ctl_a_select = 0b11;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0x55);
    assert_eq!(regs.dbg_reg_state_1, 0xFF);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xBE);

    regs.main_bus = 0xDE;
    regs.ctl_a_select = 0b01;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0x55);
    assert_eq!(regs.dbg_reg_state_1, 0xDE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xBE);

    regs.main_bus = 0xAD;
    regs.ctl_a_select = 0b00;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xDE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xBE);

    // Ignore writes when write_en = 0
    regs.main_bus = 0x55;
    regs.ctl_a_select = 0b00;
    regs.ctl_write_en = 0;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xDE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xBE);

    Ok(())
}

#[test]
// #[snafu::report]
fn read_value_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut regs = runtime.create_model_simple::<RegisterFile>().unwrap();

    const RESULTS: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
    for i in 0..4 {
        write_reg(&mut regs, i, RESULTS[i as usize]);
    }

    for a in 0..4 {
        for b in 0..4 {
            for pc_sel in 0..=1 {
                regs.ctl_a_select = a;
                regs.ctl_b_select = b;
                regs.ctl_address_select = pc_sel;
                do_clock(&mut regs);

                assert_eq!(regs.reg_a, RESULTS[a as usize]);
                assert_eq!(regs.reg_b, RESULTS[b as usize]);
                if pc_sel == 0 {
                    assert_eq!(regs.reg_address, RESULTS[0b11]);
                } else {
                    assert_eq!(regs.reg_address, RESULTS[b as usize]);
                }
            }
        }
    }

    Ok(())
}

#[test]
// #[snafu::report]
fn swap_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut regs = runtime.create_model_simple::<RegisterFile>().unwrap();

    const RESULTS: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
    for i in 0..4 {
        // reverse for reading order
        write_reg(&mut regs, i, RESULTS[3 - i as usize]);
    }

    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    // Swap
    regs.ctl_swap_en = 1;
    regs.ctl_a_select = 0b00;
    regs.ctl_b_select = 0b10;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    // Do nothing if no swap
    regs.ctl_swap_en = 0;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    // Swap with self is noop
    regs.ctl_swap_en = 1;
    regs.ctl_a_select = 0b11;
    regs.ctl_b_select = 0b11;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    // Swap again
    regs.ctl_swap_en = 1;
    regs.ctl_a_select = 0b11;
    regs.ctl_b_select = 0b01;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xAD);
    assert_eq!(regs.dbg_reg_state_1, 0xDE);
    assert_eq!(regs.dbg_reg_state_2, 0xEF);
    assert_eq!(regs.dbg_reg_state_3, 0xBE);

    Ok(())
}

#[test]
// #[snafu::report]
fn reset_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut regs = runtime.create_model_simple::<RegisterFile>().unwrap();
    regs.reset = 0;
    regs.clock = 0;
    regs.eval();

    const RESULTS: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
    for i in 0..4 {
        // reverse for reading order
        write_reg(&mut regs, i, RESULTS[3 - i as usize]);
    }

    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    // Reset sync
    regs.reset = 1;
    regs.clock = 1;
    regs.eval();
    assert_eq!(regs.dbg_reg_state_0, 0x00);
    assert_eq!(regs.dbg_reg_state_1, 0x00);
    assert_eq!(regs.dbg_reg_state_2, 0x00);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    regs.clock = 0;
    regs.eval();

    // Entering data is noop under reset
    regs.clock = 1;
    regs.main_bus = 0xAB;
    regs.eval();
    regs.clock = 0;
    regs.eval();
    assert_eq!(regs.dbg_reg_state_0, 0x00);
    assert_eq!(regs.dbg_reg_state_1, 0x00);
    assert_eq!(regs.dbg_reg_state_2, 0x00);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    // Coming out of reset restores function
    regs.reset = 0;
    regs.eval();
    write_reg(&mut regs, 0b00, 0xAB);
    assert_eq!(regs.dbg_reg_state_0, 0xAB);
    assert_eq!(regs.dbg_reg_state_1, 0x00);
    assert_eq!(regs.dbg_reg_state_2, 0x00);
    assert_eq!(regs.dbg_reg_state_3, 0x00);

    Ok(())
}

#[test]
// #[snafu::report]
fn inc_pc_tests() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut regs = runtime.create_model_simple::<RegisterFile>().unwrap();

    const RESULTS: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
    for i in 0..4 {
        // reverse for reading order
        write_reg(&mut regs, i, RESULTS[3 - i as usize]);
    }

    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xDE);

    regs.ctl_inc_pc = 1;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xDF);
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xE0);
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xE1);

    // Only increment when enabled
    regs.ctl_inc_pc = 0;
    do_clock(&mut regs);
    assert_eq!(regs.dbg_reg_state_0, 0xEF);
    assert_eq!(regs.dbg_reg_state_1, 0xBE);
    assert_eq!(regs.dbg_reg_state_2, 0xAD);
    assert_eq!(regs.dbg_reg_state_3, 0xE1);

    Ok(())
}

fn write_reg(regs: &mut RegisterFile, reg: u8, data: u8) {
    regs.main_bus = data;
    regs.ctl_a_select = reg;
    regs.ctl_write_en = 1;
    do_clock(regs);
    match reg {
        0b00 => assert_eq!(regs.dbg_reg_state_0, data),
        0b01 => assert_eq!(regs.dbg_reg_state_1, data),
        0b10 => assert_eq!(regs.dbg_reg_state_2, data),
        0b11 => assert_eq!(regs.dbg_reg_state_3, data),
        _ => panic!("Register out of range, expected [0, 3] got {reg}"),
    };
    regs.ctl_write_en = 0;
}

fn do_clock(regs: &mut RegisterFile) {
    regs.eval();
    regs.clock = 1;
    regs.eval();
    regs.clock = 0;
    regs.eval();
}
