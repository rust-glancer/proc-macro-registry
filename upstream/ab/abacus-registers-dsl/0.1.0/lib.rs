use abacus_registers::{process_register_block, tock_registers};
use tock_registers::{
    register_bitfields,
    registers::{ReadOnly, ReadWrite, WriteOnly},
};

register_bitfields![u32, Value [ FLAG OFFSET(0) NUMBITS(1) [] ]];

#[repr(C)]
#[process_register_block(peripheral_name = "Demo", register_base_addr = 0, states = [(Off), (On)])]
struct Peripheral {
    #[RegAttributes([On], ReadOnly)]
    value: ReadOnly<u32, Value::Register>,
}

pub fn into_state(reg: DemoRegisters<On>) -> DemoStateEnum {
    reg.into()
}
