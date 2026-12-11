use rustpython_vm::{FromArgs, PyPayload, Traverse, pyclass, pymodule, pystruct_sequence_data};

#[derive(FromArgs)]
pub struct Args {
    #[pyarg(named, default = None)]
    pub count: Option<u32>,
}

#[derive(Traverse)]
pub struct PythonObject {
    pub child: rustpython_vm::PyObjectRef,
    #[pytraverse(skip)]
    pub flags: u32,
}

#[pyclass(module = false, name = "sample")]
#[derive(Debug, PyPayload)]
pub struct Payload {
    pub count: u32,
}

#[pymodule]
pub mod payload {}

#[pystruct_sequence_data(try_from_object)]
pub struct TupleData {
    pub name: String,
    #[pystruct_sequence(skip)]
    pub hidden: u32,
}

fn check_sequence<T: rustpython_vm::types::PyStructSequenceData + rustpython_vm::TryFromObject>() {}

const _: fn() = check_sequence::<TupleData>;

pub fn compile_sample() -> rustpython_vm::frozen::FrozenCodeObject<&'static [u8]> {
    rustpython_vm::py_compile!(source = "x = 1")
}
