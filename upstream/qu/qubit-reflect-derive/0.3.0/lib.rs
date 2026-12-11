#[qubit_reflect::Reflect(local_only)]
pub struct Record {
    pub value: u32,
}

qubit_reflect::reflect_external_trait!(pub DebugHandle = ::core::fmt::Debug);
