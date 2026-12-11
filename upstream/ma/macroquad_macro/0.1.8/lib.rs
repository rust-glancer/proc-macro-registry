use macroquad::experimental::scene::{CapabilityTrait, HandleUntyped, NodeWith};

#[macroquad::main("Demo")]
pub async fn main() {
    macroquad::window::next_frame().await;
}

mod with_config {
    fn config() -> macroquad::window::Conf {
        macroquad::window::Conf::default()
    }

    #[macroquad::main(config)]
    pub async fn main() {}
}

#[macroquad::test]
async fn check_frame() {
    macroquad::window::next_frame().await;
}

#[derive(CapabilityTrait)]
pub struct Ability {
    pub apply: fn(node: HandleUntyped, amount: u32) -> bool,
}

pub fn run(node: &NodeWith<Ability>) -> bool {
    node.apply(5)
}

mod renamed {
    use macroquad as mq;

    #[mq::main("Demo")]
    #[macroquad(crate_rename = "mq")]
    pub async fn main() -> Result<(), std::io::Error> {
        Ok(())
    }
}
