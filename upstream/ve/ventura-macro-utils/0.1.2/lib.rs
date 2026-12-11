use ventura_macro_utils::backend;

#[backend(target = metal, work_type = compute)]
fn kernel(#[buffer(0)] data: &mut [f32]) {
    data[0] = 1.0;
}

#[backend(work_type = "shader", target = "metal")]
fn fragment(input: f32) -> [f32; 4] {
    [input; 4]
}

pub fn simulate(data: &mut [f32; 1]) -> [f32; 4] {
    kernel(data);
    fragment(data[0])
}
