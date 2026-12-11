pub fn graph() -> hydroflow::scheduled::graph::Hydroflow<'static> {
    hydroflow::datalog!(
        r#"
        .static input `vec![(1u32, 2u32)]`
        .output out `for_each(|_| ())`

        out(y, x) :- input(x, y).
        "#
    )
}
