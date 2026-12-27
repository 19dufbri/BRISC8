use brisc8asm::assemble;
use marlin::{verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions}, verilog::prelude::verilog};
use snafu::{ResultExt, Whatever};
use std::{cell::RefCell, path::Path};

#[verilog(src = "./sv/soc/brisc8_soc_tb.sv", name = "brisc8_soc_tb")]
pub struct Brisc8Soc;

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("target/build"),
        &[
            "../rtl/brisc8_cpu/brisc8_pkg.sv".as_ref(),
            "./sv/soc/brisc8_soc_tb.sv".as_ref(),
        ],
        &[
            "../rtl/brisc8_cpu".as_ref(),
            "../rtl/mem".as_ref(),
            "../rtl/soc".as_ref(),
            "../rtl/periph".as_ref(),
        ],
        [dpi_load_byte],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

thread_local! {
    static IMAGE: RefCell<[u8; 256]> = RefCell::new([0; 256]);
}

#[verilog::dpi]
pub extern "C" fn dpi_load_byte(addr: u8, data: &mut u8) {
    *data = IMAGE.with_borrow(|m| m[addr as usize]);
}

#[test]
#[snafu::report]
fn ram_setup() -> Result<(), Whatever> {
    // identity mapping
    IMAGE.with_borrow_mut(|mem| {
        for i in 0..=255 {
            mem[i] = i as u8;
        }
    });

    let runtime = construct_rt()?;
    let mut soc = runtime.create_model_simple::<Brisc8Soc>().whatever_context("Couldn't create verilator model.")?;
    soc.eval();

    soc.reset = 1;
    soc.clock = 1;
    soc.eval();

    for i in 0..=255 {
        soc.dbg_ram_addr = i;
        soc.eval();
        assert_eq!(soc.dbg_ram_data, i);
    }

    Ok(())
}

#[test]
#[snafu::report]
fn prog_0_read_write_halt() -> Result<(), Whatever> {
    // identity mapping
    let (program, _) = assemble(include_str!("./asm/0_read_write_halt.b8a").as_bytes());
    IMAGE.replace(program);

    let runtime = construct_rt()?;
    let mut soc = runtime.create_model_simple::<Brisc8Soc>().whatever_context("Couldn't create verilator model.")?;
    soc.clock = 0;
    soc.reset = 1;
    soc.eval();

    soc.clock = 1;
    soc.eval();

    soc.reset = 0;

    let mut count = 0;
    while soc.halt == 0 {
        assert!(count < 11, "Took too long, infinite loop?");

        soc.clock = 0;
        soc.eval();
        soc.clock = 1;
        soc.eval();
        soc.clock = 0;
        soc.eval();
        soc.clock = 1;
        soc.eval();

        count += 1;
    }

    soc.dbg_ram_addr = 0xFE;
    soc.eval();
    assert_eq!(soc.dbg_ram_data, 0xDE);
    soc.dbg_ram_addr = 0xFF;
    soc.eval();
    assert_eq!(soc.dbg_ram_data, 0xAD);

    Ok(())
}

