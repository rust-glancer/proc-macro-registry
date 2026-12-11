use subenum::subenum;

#[subenum(Edible(derive(Copy)))]
#[derive(Clone, Debug, PartialEq)]
pub enum Plant {
    #[subenum(Edible)]
    Basil,
    #[subenum(Edible)]
    Tomato(u8),
    Pine,
}

pub fn convert(plant: Plant) -> Result<Edible, EdibleConvertError> {
    Edible::try_from(plant)
}
