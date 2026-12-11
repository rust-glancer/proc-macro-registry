use cargo_snippet::snippet;

#[snippet("rotation")]
pub fn rotate(bits: u32) -> u32 {
    bits.rotate_left(3)
}

#[snippet(name = "job", include = "rotation")]
pub struct Job {
    pub id: u32,
}

pub fn witness(job: Job) -> u32 {
    rotate(job.id)
}
