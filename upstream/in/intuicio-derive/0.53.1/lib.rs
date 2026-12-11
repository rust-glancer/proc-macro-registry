#![allow(dead_code)]

use intuicio_derive::{IntuicioEnum, IntuicioStruct, intuicio_function, intuicio_methods};

#[derive(Default, IntuicioStruct)]
pub struct Counter {
    value: u32,
}

#[derive(IntuicioEnum)]
#[repr(u8)]
pub enum Mode {
    Idle,
    Active,
}

#[intuicio_function(module_name = "math")]
pub fn sum(x: i32, y: i32) -> i32 {
    x + y
}

#[intuicio_methods(module_name = "counter")]
impl Counter {
    pub fn reset(&mut self) {
        self.value = 0;
    }

    #[intuicio_method]
    pub fn get(&self) -> u32 {
        self.value
    }
}
