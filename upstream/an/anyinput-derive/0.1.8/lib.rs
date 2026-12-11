use anyinput::anyinput;

#[anyinput]
pub fn len(text: AnyString) -> usize {
    text.len()
}

#[anyinput]
pub fn components(path: AnyPath) -> usize {
    path.iter().count()
}

#[anyinput]
pub fn count<T>(values: AnyIter<T>) -> usize {
    values.count()
}

#[anyinput]
pub fn paths(values: AnyIter<AnyPath>) -> usize {
    values.map(|path| path.as_ref().iter().count()).sum()
}

#[anyinput]
pub fn array(values: AnyArray<u32>) -> usize {
    values.len()
}

#[anyinput]
pub fn together(a: AnyString, b: AnyString) -> usize {
    a.len() + b.len()
}

pub fn facade_calls() -> [usize; 6] {
    [
        len("a"),
        components("a/b"),
        count([1, 2]),
        paths(["a", "b/c"]),
        array([3, 4]),
        together("a", String::from("b")),
    ]
}
