#[derive(asserteq_pretty_macros::PrettyDiff)]
pub struct Entry<T>
where
    T: asserteq_pretty::PrettyDiff + PartialEq,
{
    pub value: T,
}

pub mod tuples {
    pub trait PrettyDiff: PartialEq {
        fn pretty_diff(left: &Self, right: &Self) -> String;
    }

    asserteq_pretty_macros::impl_tuple!(1);
    asserteq_pretty_macros::impl_tuple!(2);
}
