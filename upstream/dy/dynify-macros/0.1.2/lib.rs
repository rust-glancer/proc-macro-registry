#[dynify::dynify]
pub trait Reader {
    async fn read(&mut self, limit: usize) -> String;
}

#[dynify::dynify]
pub async fn square(value: u32) -> u32 {
    value * value
}

pub fn prepare_square(value: u32) {
    let _ = dyn_square(value);
}

#[dynify::dynify(prepare_double)]
pub async fn double(value: u32) -> u32 {
    value * 2
}

#[dynify::dynify(remote = "crate::square")]
pub async fn wrap_square(value: u32) -> u32 {
    unreachable!()
}
