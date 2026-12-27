use marlin::{verilator::{AsDynamicVerilatedModel, VerilatorRuntime, VerilatorRuntimeOptions}, verilog::prelude::verilog};
use snafu::{ResultExt, Whatever};
use std::path::Path;

#[verilog(src = "../rtl/mem/ram.sv", name = "ram")]
pub struct Ram;

const READ: u8 = 1;
const WRITE: u8 = 0;

fn construct_rt() -> Result<VerilatorRuntime, Whatever> {
    VerilatorRuntime::new(
        Path::new("target/build"),
        &[
            "../rtl/mem/ram.sv".as_ref(),
        ],
        &[],
        [dpi_load_byte],
        VerilatorRuntimeOptions::default(),
    ).whatever_context("Couldn't create verilator runtime.")
}

#[verilog::dpi]
pub extern "C" fn dpi_load_byte(_addr: u8, data: &mut u8) {
    *data = 0x00;
}

#[test]
#[snafu::report]
fn read_writes() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut ram = runtime.create_model_simple::<Ram>().unwrap();

    do_cycle(&mut ram, 0x00, 0x00, READ);
    assert_eq!(ram.bus_rdata, 0x00);

    do_cycle(&mut ram, 0xDE, 0xAD, READ);
    assert_eq!(ram.bus_rdata, 0x00);

    do_cycle(&mut ram, 0xDE, 0xAD, WRITE);
    assert_eq!(ram.bus_rdata, 0x00);

    do_cycle(&mut ram, 0xDE, 0xAD, WRITE);
    assert_eq!(ram.bus_rdata, 0xAD);

    do_cycle(&mut ram, 0x00, 0xFF, WRITE);
    assert_eq!(ram.bus_rdata, 0x00);

    do_cycle(&mut ram, 0x00, 0xFF, WRITE);
    assert_eq!(ram.bus_rdata, 0xFF);

    do_cycle(&mut ram, 0xDE, 0xFF, READ);
    assert_eq!(ram.bus_rdata, 0xAD);

    do_cycle(&mut ram, 0xDE, 0xFF, READ);
    assert_eq!(ram.bus_rdata, 0xAD);

    do_cycle(&mut ram, 0xDE, 0xFF, WRITE);
    assert_eq!(ram.bus_rdata, 0xAD);

    Ok(())
}

#[test]
#[snafu::report]
fn random_fill() -> Result<(), Whatever> {
    let runtime = construct_rt()?;
    let mut ram = runtime.create_model_simple::<Ram>().unwrap();

    // dummy cycle to init
    do_cycle(&mut ram, 0x00, 0x00, READ);

    let order = |x: u8| x.wrapping_add(0xBA).wrapping_mul(45);
    let data = |x: u8| x.wrapping_add(0xCA).wrapping_mul(111);

    for addr in 0..=255u8 {
        do_cycle(&mut ram, addr, data(addr), WRITE);
    }

    for i in 0..=255u8 {
        let addr = order(i);
        do_cycle(&mut ram, addr, 0x00, READ);
        assert_eq!(ram.bus_rdata, data(addr));
    }

    Ok(())
}

fn do_cycle(ram: &mut Ram, addr: u8, wdata: u8, rw: u8) {
    ram.bus_addr = addr;
    ram.bus_wdata = wdata;
    ram.bus_ctl_rw = rw;
    ram.clock = 1;
    ram.eval();

    ram.clock = 0;
    ram.eval();
}
