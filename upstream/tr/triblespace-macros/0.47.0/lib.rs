use triblespace::prelude::*;

mod schema {
    use triblespace::prelude::inlineencodings::ShortString;
    use triblespace::prelude::*;

    attributes! {
        pub name: ShortString;
    }
}

pub fn first_path() {
    let _ = path_expr!(schema::name).compile();
}

pub fn check_queries() -> (bool, usize, usize) {
    let mut set = TribleSet::new();
    let record = ufoid();
    set += entity! { &record @ schema::name: "sample" };

    let exists = exists!(pattern!(&set, [{ schema::name: "sample" }]));
    let found = find!(
        (record: Inline<_>),
        pattern!(&set, [{ ?record @ schema::name: "sample" }])
    )
    .count();
    let matches = find!(
        (record: Inline<_>),
        pattern_changes!(&set, &set, [{ ?record @ schema::name: "sample" }])
    )
    .count();
    (exists, found, matches)
}

#[cfg(feature = "formatter-wasm")]
#[value_formatter(const_wasm = SAMPLE_WASM, vis(pub))]
fn sample(raw: &[u8; 32], out: &mut impl core::fmt::Write) -> Result<(), u32> {
    write!(out, "{raw:02X?}").map_err(|_| 1)
}
