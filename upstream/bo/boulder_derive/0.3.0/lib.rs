use boulder::{Buildable, Builder, Const, Generatable, Generator, Pattern, Repeat};

#[derive(Buildable, Generatable)]
pub struct Person {
    #[boulder(generator = Repeat!("read", "write"))]
    pub action: String,
}

pub fn sample() -> String {
    let item = Person::builder().build();
    Pattern!("{}!", Const(item.action)).generate()
}
