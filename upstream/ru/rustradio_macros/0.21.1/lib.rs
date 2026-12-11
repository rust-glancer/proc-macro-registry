use rustradio::block::{Block, BlockName};
use rustradio::stream::{ReadStream, WriteStream};

#[derive(rustradio_macros::Block)]
#[rustradio(new, sync)]
pub struct Scale {
    #[rustradio(in)]
    source: ReadStream<f32>,
    #[rustradio(out)]
    output: WriteStream<f32>,
    gain: f32,
}

impl Scale {
    fn process_sync(&self, sample: f32) -> f32 {
        sample * self.gain
    }
}

pub fn verify(source: ReadStream<f32>) -> rustradio::Result<ReadStream<f32>> {
    let (block, output) = Scale::new(source, 2.0)?;
    let _: &dyn Block = &block;
    assert_eq!(block.block_name(), "Scale");
    Ok(output)
}
