use memflow::prelude::v1::{Batcher as BatchFields, ByteSwap as SwapBytes, Pod as PlainData};

#[derive(BatchFields)]
pub struct Sample {
    #[batch(offset = 0)]
    pub value: u32,
}

#[derive(SwapBytes, PlainData)]
#[repr(C)]
pub struct Pair {
    pub left: u32,
    pub right: u32,
}

pub mod connector {
    use memflow::plugins::connector::{ConnectorArgs, ConnectorInstanceArcBox};
    use memflow::prelude::v1::{
        connector as plugin, Error, ErrorKind, ErrorOrigin, LibArc, Result,
    };

    #[plugin(name = "witness_connector", return_wrapped = true, help_fn = "help")]
    pub fn factory(
        _args: &ConnectorArgs,
        _lib: LibArc,
    ) -> Result<ConnectorInstanceArcBox<'static>> {
        Err(Error(ErrorOrigin::Connector, ErrorKind::NotSupported))
    }

    fn help() -> String {
        String::from("Witness plugin")
    }
}

pub mod os {
    use memflow::plugins::os::{OsArgs, OsInstanceArcBox};
    use memflow::prelude::v1::{os as plugin, Error, ErrorKind, ErrorOrigin, LibArc, Result};

    #[plugin(name = "witness_os", return_wrapped = true)]
    pub fn factory(_args: &OsArgs, _lib: LibArc) -> Result<OsInstanceArcBox<'static>> {
        Err(Error(ErrorOrigin::OsLayer, ErrorKind::NotSupported))
    }
}

#[test]
fn plain_data_batched_and_byte_swap_traits_are_available() {
    use memflow::{dataview::Pod, mem::Batchable, types::ByteSwap};

    fn assert_pod<T: Pod>() {}
    fn assert_batchable<T: Batchable>() {}
    assert_pod::<Pair>();
    assert_batchable::<Sample>();
    let mut pair = Pair { left: 1, right: 2 };
    pair.byte_swap();
    assert_eq!(
        (pair.left, pair.right),
        (1u32.swap_bytes(), 2u32.swap_bytes())
    );
}
