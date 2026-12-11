use hydroplane::{Gang, kernel};

#[kernel(scalar = f32, unroll = 4)]
pub fn weight(ctx: Gang, factor: f32) -> f32 {
    ctx.splat(factor).reduce_sum()
}

pub fn dispatch_weight(factor: f32) -> f32 {
    weight(factor)
}
