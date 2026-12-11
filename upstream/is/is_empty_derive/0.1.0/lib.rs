#![allow(dead_code)]

#[derive(is_empty::IsEmpty)]
struct Filter<T>
where
    T: is_empty::IsEmpty,
{
    value: T,
    #[is_empty(if = "Vec::is_empty")]
    ids: Vec<u32>,
}

fn check_filter<T: is_empty::IsEmpty>(filter: &Filter<T>) -> bool {
    is_empty::IsEmpty::is_empty(filter)
}
