use integral_enum::integral_enum;

#[integral_enum]
pub enum Animal {
    Cat,
    Dog,
}

#[integral_enum(i16)]
pub enum Person {
    First = -8,
    Second,
    Last = 20,
}

pub fn person(index: i16) -> Result<Person, ()> {
    Person::try_from(index)
}
