#[derive(Clone, Debug)]
pub struct Number(pub u8);

#[derive(Clone, Debug)]
pub enum Token {
    Number(Number),
}

#[derive(Debug)]
pub enum Entry {
    Only(Box<Number>),
}

pub struct Yacc;

lr_parser::impl_lr_parser!(LR1 Entry [Number] [[Entry [Only [Number]]]]);
