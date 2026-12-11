#![no_std]

pub use orbit_chip::PortPeripheral;
use orbit_common_proc_macro::define_ports;

pub enum PortKinds {
    USART1,
}

const USART1_IRQ: usize = 32;

define_ports!(usart1 = USART1_IRQ);
