use espresso_logic::{expr, BoolExpr};

pub fn requirement(enabled: BoolExpr) -> BoolExpr {
    expr!(enabled * "connected")
}
