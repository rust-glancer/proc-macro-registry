use iterate_proc_macro::iterate;

pub fn check() -> Vec<u32> {
    iterate![5, ..7..9, 10].collect()
}
