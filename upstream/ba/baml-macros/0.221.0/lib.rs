use baml::{BamlDecode, BamlEncode, BamlSerde};

#[derive(BamlEncode, BamlDecode)]
#[baml(name = "Person")]
pub struct User {
    #[baml(name = "display_name")]
    pub name: String,
    #[baml(skip)]
    pub internal_id: String,
}

#[derive(BamlEncode, BamlDecode, PartialEq, Eq, Hash)]
#[baml(name = "Color")]
pub enum Shade {
    #[baml(name = "GREEN")]
    Green,
    Red,
}

impl std::str::FromStr for Shade {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "GREEN" => Ok(Self::Green),
            "Red" => Ok(Self::Red),
            _ => Err(()),
        }
    }
}

#[derive(BamlSerde)]
#[baml(union)]
pub enum Constants {
    #[baml(literal_string = "yes")]
    Yes,
    #[baml(literal_int = 3)]
    Count,
    #[baml(literal_bool = true)]
    Enabled,
}
