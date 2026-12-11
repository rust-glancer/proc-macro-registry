use triblespace_core::macros::{attributes, entity, pattern, pattern_changes};
use triblespace_core::prelude::*;

mod schema {
    use triblespace_core::macros::attributes;
    use triblespace_core::prelude::inlineencodings::ShortString;

    attributes! {
        pub title: ShortString;
    }
}

pub fn query_count() -> (usize, usize) {
    let mut set = TribleSet::new();
    set += entity! { schema::title: "sample" };
    let before = find!((item: Inline<_>), pattern!(&set, [{ ?item @ schema::title: "sample" }]));
    let after = find!((item: Inline<_>), pattern_changes!(&set, &set, [{ ?item @ schema::title: "sample" }]));
    (before.count(), after.count())
}

#[cfg(feature = "formatter-wasm")]
#[triblespace_core::macros::value_formatter(const_wasm = SAMPLE_WASM)]
pub fn formatter(raw: &[u8; 32], out: &mut impl core::fmt::Write) -> Result<(), u32> {
    write!(out, "{raw:02X?}").map_err(|_| 1)
}
