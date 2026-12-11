#[derive(randerive::Rand)]
pub struct Config {
    pub attempt: u32,
    pub enabled: bool,
}

pub fn sample<R: rand::Rng>(rng: &mut R) -> Config {
    rng.r#gen()
}
