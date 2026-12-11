use memoise::{memoise, memoise_map};

#[memoise(key)]
pub fn indexed(key: usize) -> usize {
    key + 1
}

#[memoise_map(key)]
pub fn mapped(key: usize) -> usize {
    key * 2
}

pub fn reset_both() {
    indexed_reset();
    mapped_reset();
}

#[memoise(0 <= page <= 10, limit < 10)]
pub fn pair(page: usize, limit: usize) -> usize {
    page + limit
}

pub fn reset_pair() {
    pair_reset();
}
