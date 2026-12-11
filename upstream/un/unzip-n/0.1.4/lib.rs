use unzip_n::{unzip_n, unzip_n_nostd};

unzip_n!(pub 3);

pub fn triples(values: impl Iterator<Item = (u32, u16, bool)>) -> (Vec<u32>, Vec<u16>, Vec<bool>) {
    values.unzip_n_vec()
}

mod pairs {
    use super::unzip_n_nostd;

    unzip_n_nostd!(SplitPairs 2);

    pub fn split(values: impl Iterator<Item = (i32, bool)>) -> (Vec<i32>, Vec<bool>) {
        values.unzip_n()
    }
}

pub use pairs::split;
