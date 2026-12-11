rustmorphism::polymorphic_fn! {
    pub fn adjust(value: i32) -> i32 {
        { value + 1 },
        { value * 2 }
    }
}
