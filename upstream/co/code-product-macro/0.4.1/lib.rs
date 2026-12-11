use code_product_macro::{product, product_items};

product! { pub struct $((Foo)(Bar)(Baz)) (u32); }
product_items! { struct $((Left)(Right)) (String); }

pub fn pair() -> (Foo, Bar) {
    (Foo(1), Bar(2))
}
