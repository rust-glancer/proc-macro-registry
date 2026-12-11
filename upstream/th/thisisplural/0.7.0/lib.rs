use thisisplural::Plural;

#[derive(Plural)]
pub struct Numbers(Vec<u32>);

#[derive(Plural)]
#[plural(iter, len)]
pub struct Names<T>(Vec<T>);

pub fn exercise() -> (usize, Vec<u32>) {
    let numbers: Numbers = [1, 2, 3].into_iter().collect();
    (numbers.len(), numbers.into_iter().collect())
}

#[derive(Plural)]
pub struct Items {
    values: Vec<u32>,
}

pub fn named_plural() -> usize {
    Items::from(vec![1, 2]).len()
}
