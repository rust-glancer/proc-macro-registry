#[derive(Debug, cucumber::World)]
#[world(init = build)]
pub struct World {
    pub count: u32,
}

fn build() -> World {
    World { count: 0 }
}

#[derive(cucumber::Parameter)]
#[param(regex = "red|blue", name = "color")]
pub enum Color {
    Red,
    Blue,
}

impl std::str::FromStr for Color {
    type Err = std::io::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "red" => Ok(Self::Red),
            "blue" => Ok(Self::Blue),
            _ => Err(std::io::ErrorKind::InvalidInput.into()),
        }
    }
}

#[cucumber::given("set up")]
fn setup(world: &mut World) {
    world.count = 0;
}

#[cucumber::when(regex = "count ([0-9]+)")]
fn count(world: &mut World, count: u32) {
    world.count = count;
}

#[cucumber::then(expr = "{int} items")]
fn check(world: &mut World, count: u32) {
    assert_eq!(world.count, count);
}

pub async fn scenario() -> Result<World, <World as cucumber::World>::Error> {
    <World as cucumber::World>::new().await
}

#[derive(cucumber::Parameter)]
#[param(regex = "red|blue")]
pub struct DefaultColor(pub Color);

impl std::str::FromStr for DefaultColor {
    type Err = std::io::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

pub const COLOR_PARAMETER: &str = <DefaultColor as cucumber::Parameter>::NAME;
