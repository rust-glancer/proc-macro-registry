use associated::Associated;

#[derive(Associated)]
#[associated(Type = &'static str)]
pub enum Letter {
    #[assoc_const("alpha")]
    A,
    #[assoc(&"bravo")]
    B = 3,
}
