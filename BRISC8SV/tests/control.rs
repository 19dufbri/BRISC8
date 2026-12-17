use brisc8sv::components::control::Control;
use marlin::verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions, reexports::snafu::ResultExt};
use snafu::Whatever;
use std::path::Path;
use test_case::test_case;

#[test]
//#[snafu::report]
fn reset() {
    let runtime = VerilatorRuntime::new(
        Path::new("build"),
        &[
            "src/sv/main_bus_src.sv".as_ref(),
            "src/sv_tb/control_tb.sv".as_ref(),
            "src/sv/control.sv".as_ref()
        ],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    )
    .unwrap();

    let mut control = runtime.create_model_simple::<Control>().unwrap();
    control.eval();

    // Reset start, synchronous so doen't change until positive clock edge
    control.main_bus = 0x11;
    control.clock = 0;
    control.reset = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.dbg_instruction, 0x00);
    
    control.main_bus = 0x22;
    control.clock = 1;
    control.reset = 1;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x22);

    // Now waiting for 
    control.main_bus = 0x33;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x22);

    control.main_bus = 0x44;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.dbg_instruction, 0x22);

    control.main_bus = 0x55;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.dbg_instruction, 0x22);

    control.main_bus = 0x66;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x66);

    control.main_bus = 0x77;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 1);
    assert_eq!(control.ctl_pc_inc, 0);
    assert_eq!(control.dbg_instruction, 0x66);

    control.main_bus = 0x88;
    control.clock = 1;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.dbg_instruction, 0x66);

    control.main_bus = 0x99;
    control.clock = 0;
    control.reset = 0;
    control.eval();

    assert_eq!(control.dbg_phase, 0);
    assert_eq!(control.ctl_pc_inc, 1);
    assert_eq!(control.ctl_address_select, 0);
    assert_eq!(control.dbg_instruction, 0x66);
}

#[test_case(0, 0x0, 0x00000000 ; "zeros")]
#[test_case(0, 0xF, 0x000000FF ; "sign_extend")]
#[test_case(1, 0xF, 0x0000FF00 ; "register_select")]
//#[snafu::report]
fn load_imm_low(reg: u8, imm: u8, exp_result: u32) {
    let runtime = VerilatorRuntime::new(
        Path::new("build"),
        &[
            "src/sv/main_bus_src.sv".as_ref(),
            "src/sv_tb/control_tb.sv".as_ref(),
            "src/sv/control.sv".as_ref()
        ],
        &[],
        [],
        VerilatorRuntimeOptions::default(),
    )
    .unwrap();

    let mut control = runtime.create_model_simple::<Control>().unwrap();
    control.eval();

    let opcode = (imm & 0x0C << 2) | (reg & 0x3 << 2) | (imm & 0x3);
    control.main_bus = opcode;

    control.clock = 1;
    control.reset = 1;
    control.eval();

    control.clock = 0;
    control.reset = 0;
    control.eval();
    control.clock = 1;
    control.eval();

    assert_eq!(control.dbg_instruction, opcode);
    
    control.reset = 0;
    control.eval();



    control.clock = 1;
}
    