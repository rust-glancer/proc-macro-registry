#[rtaichi::kernel]
fn update(value: i32, #[ti(ndim = 2)] table: NdArray<i32>) {
    table[(0, 0)] = value;
}

pub const UPDATE: fn(i32, &rtaichi::NdArray<i32>) -> rtaichi::Result<()> = update;
