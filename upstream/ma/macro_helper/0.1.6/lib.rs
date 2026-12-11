use macro_helper::{
    as_mut_ref_token, as_ref_token, count_spec_tokens, count_tokens, eval_encoded, expansion_bucle,
    expansion_bucle_counted, proto,
};

pub const COUNT: usize = count_tokens!(first second);
pub const MATCHES: usize = count_spec_tokens!(a a b a => a);

pub fn example(mut by_name: u32) -> (u32, Vec<u32>) {
    let copy = *as_ref_token!(&mut by_name);
    *as_mut_ref_token!(&by_name) += 1;

    let mut values = Vec::new();
    let mut draw = |index| values.push(index);
    expansion_bucle!(draw(9); => 3);
    expansion_bucle_counted!(draw(rep_count); => 3);
    expansion_bucle_counted!(draw(meta_lit); => 2 : 3 : 8);

    (copy + eval_encoded!("by_name"), values)
}

pub fn unfinished() -> ! {
    proto!(next step)
}
