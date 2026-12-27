use std::cell::Cell;

use crate::peripherals::Peripheral;

pub struct System {
    halt: Cell<bool>,
}

impl System {
    pub fn new() -> Self {
        System {
            halt: Cell::new(false),
        }
    }

    pub fn is_halted(&self) -> bool {
        self.halt.get()
    }
}

impl Peripheral for System {
    fn do_cycle(&self) -> () { }

    fn do_write(&self, _addr: u8, value: u8) -> () {
        println!();
        println!("Exited with code {value}");
        self.halt.set(true);
    }

    fn do_read(&self, _addr: u8) -> u8 {
        return 0;
    }
}