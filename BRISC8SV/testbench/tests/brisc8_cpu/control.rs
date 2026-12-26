use marlin::{verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions}, verilog::prelude::verilog};
use std::path::Path;
use snafu::{ResultExt, Whatever};
use test_case::test_case;

#[verilog(src = "./sv/brisc8_cpu/control_tb.sv", name = "control_tb")]
pub struct Control;

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("build"),
        &[
            "../rtl/brisc8_cpu/alu.sv".as_ref(),
            "../rtl/brisc8_cpu/main_bus_src.sv".as_ref(),
            "./sv/brisc8_cpu//control_tb.sv".as_ref(),
            "../rtl/brisc8_cpu/control.sv".as_ref()
        ],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

#[test]
#[snafu::report]
fn reset() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut control = runtime.create_model_simple::<Control>().whatever_context("Failed to construct model.")?;
    control.eval();

    // Reset start, synchronous so doen't change until positive clock edge
    control.main_bus = 0x11;
    control.clock = 0;
    control.reset = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.bus_ctl_rw, 1);
    assert_eq!(control.dbg_instruction, 0x00);
    
    control.main_bus = 0x22;
    control.clock = 1;
    control.reset = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.bus_ctl_rw, 1);
    assert_eq!(control.dbg_instruction, 0x22);

    control.main_bus = 0x33;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.bus_ctl_rw, 1);
    assert_eq!(control.dbg_instruction, 0x22);

    control.main_bus = 0x44;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x44);

    control.main_bus = 0x55;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x44);

    control.main_bus = 0x66;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.bus_ctl_rw, 1);
    assert_eq!(control.dbg_instruction, 0x44);

    control.main_bus = 0x77;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.bus_ctl_rw, 1);
    assert_eq!(control.dbg_instruction, 0x44);

    control.main_bus = 0x88;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x88);

    control.main_bus = 0x99;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x88);

    Ok(())
}

#[test]
fn phase0() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut control = runtime.create_model_simple::<Control>().whatever_context("Failed to construct model.")?;
    control.clock = 0;
    control.reset = 1;
    control.eval();
    control.clock = 1;
    control.eval();
    control.clock = 0;
    control.reset = 0;
    control.eval();

    for instruction in 0..=255 {
        control.main_bus = instruction;
        control.clock = 1;
        control.eval();

        assert_eq!(control.dbg_phase, 1);
        assert_eq!(control.dbg_instruction, instruction,    "Should have loaded instruction");

        control.main_bus = 0x00;
        control.clock = 0;
        control.eval();

        assert_eq!(control.dbg_phase, 1);
        assert_eq!(control.dbg_instruction, instruction,    "Should not have loaded instruction");

        control.clock = 1;
        control.eval();

        assert_eq!(control.dbg_phase, 0);
        assert_eq!(control.dbg_instruction, instruction,    "Should not have loaded instruction");
        assert_eq!(control.ctl_address_select, 0,           "Should be asking for PC for fetch");
        assert_eq!(control.bus_ctl_rw, 1,                   "Should be trying to read.");
        assert_eq!(control.ctl_pc_inc, 1,                   "Should be incrementing PC for fetch");

        control.clock = 0;
        control.eval();

        assert_eq!(control.dbg_phase, 0);
        assert_eq!(control.dbg_instruction, instruction,    "Should not have loaded instruction");
        assert_eq!(control.ctl_address_select, 0,           "Should be asking for PC for fetch");
        assert_eq!(control.bus_ctl_rw, 1,                   "Should be trying to read.");
        assert_eq!(control.ctl_pc_inc, 1,                   "Should be incrementing PC for fetch");
    }

    Ok(())
}

#[test_case(0, 0x0)]
#[test_case(1, 0xF)]
#[test_case(2, 0xA)]
#[test_case(3, 0x2)]
fn load_imm_low(reg: u8, imm: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut control = runtime.create_model_simple::<Control>().whatever_context("Failed to construct model.")?;
    control.clock = 0;
    control.reset = 1;
    control.eval();
    control.clock = 1;
    control.eval();
    control.clock = 0;
    control.reset = 0;
    control.eval();

    let instruction = 0x00 | ((imm & 0x0C) << 2) | ((reg & 0x3) << 2) | (imm & 0x3);
    control.main_bus = instruction;
    control.clock = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.dbg_instruction, instruction);
    assert_eq!(control.ctl_a_select, reg);
    assert_eq!(control.ctl_immediate, imm);
    assert_eq!(control.ctl_immediate_hilo, 0);
    assert_eq!(control.ctl_write_en, 1);
    assert_eq!(control.bus_ctl_rw, 1);

    control.main_bus = 0x00;
    control.clock = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.dbg_instruction, instruction);
    assert_eq!(control.ctl_a_select, reg);
    assert_eq!(control.ctl_immediate, imm);
    assert_eq!(control.ctl_immediate_hilo, 0);
    assert_eq!(control.ctl_write_en, 1);
    assert_eq!(control.bus_ctl_rw, 1);

    Ok(())
}


#[test_case(0, 0xC)]
#[test_case(1, 0x4)]
#[test_case(2, 0x7)]
#[test_case(3, 0x1)]
fn load_imm_high(reg: u8, imm: u8) -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut control = runtime.create_model_simple::<Control>().whatever_context("Failed to construct model.")?;
    control.clock = 0;
    control.reset = 1;
    control.eval();
    control.clock = 1;
    control.eval();
    control.clock = 0;
    control.reset = 0;
    control.eval();

    let instruction = 0x40 | ((imm & 0x0C) << 2) | ((reg & 0x3) << 2) | (imm & 0x3);
    control.main_bus = instruction;
    control.clock = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.dbg_instruction, instruction);
    assert_eq!(control.ctl_a_select, reg);
    assert_eq!(control.ctl_immediate, imm);
    assert_eq!(control.ctl_immediate_hilo, 1);
    assert_eq!(control.ctl_write_en, 1);
    assert_eq!(control.bus_ctl_rw, 1);

    control.main_bus = 0x00;
    control.clock = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.dbg_instruction, instruction);
    assert_eq!(control.ctl_a_select, reg);
    assert_eq!(control.ctl_immediate, imm);
    assert_eq!(control.ctl_immediate_hilo, 1);
    assert_eq!(control.ctl_write_en, 1);
    assert_eq!(control.bus_ctl_rw, 1);

    Ok(())
}

// #[test_case(0, 0)]
// fn add(a_reg: u8, b_reg: u8) -> Result<(), Whatever> {
//     let runtime = VerilatorRuntime::new(
//         Path::new("build"),
//         &[
//             "src/sv/main_bus_src.sv".as_ref(),
//             "src/sv_tb/control_tb.sv".as_ref(),
//             "src/sv/control.sv".as_ref()
//         ],
//         &[],
//         [],
//         VerilatorRuntimeOptions::default(),
//     ).whatever_context("Failed to construct runtime")?;

//     let mut control = runtime.create_model_simple::<Control>().whatever_context("Failed to construct model.")?;
//     control.clock = 0;
//     control.reset = 1;
//     control.eval();
//     control.clock = 1;
//     control.eval();
//     control.clock = 0;
//     control.reset = 0;
//     control.eval();

//     let instruction = 0x80 | ((a_reg & 0x3) << 2) | (b_reg & 0x3);
//     control.main_bus = instruction;
//     control.clock = 1;
//     control.eval();

//     Ok(())
// }