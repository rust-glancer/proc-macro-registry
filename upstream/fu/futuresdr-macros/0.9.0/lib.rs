use futuresdr::blocks::{NullSink, NullSource};
use futuresdr::prelude::*;
use futuresdr::runtime::dev::prelude::*;

#[derive(Block)]
#[null_kernel]
pub struct ReadBlock {
    #[input]
    input: DefaultCpuReader<u8>,
}

pub fn connect_blocks(graph: &mut Flowgraph) -> Result<()> {
    let source = NullSource::<u8>::new();
    let sink = NullSink::<u8>::new();
    connect!(graph, source.output > sink.input);
    Ok(())
}

pub async fn connect_async_blocks(graph: &mut Flowgraph) -> Result<()> {
    let source = NullSource::<u8>::new();
    let sink = NullSink::<u8>::new();
    connect_async!(graph, source.output > sink.input);
    Ok(())
}
