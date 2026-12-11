use took_macro::took;

#[took(description = "sync work")]
pub fn sync_work(input: &mut u32) {
    *input += 1;
}

#[took]
pub fn other(input: &mut u32) {
    *input += 2;
}
