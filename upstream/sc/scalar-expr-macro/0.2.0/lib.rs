use scalar_expr::{Expression, expression};

pub fn rule() -> Expression {
    expression!(field: "quantity" != 0)
}
