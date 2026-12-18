#![allow(dead_code)]

use displaydoc::Display as DocDisplay;

/// Value {0}
#[derive(DocDisplay)]
struct Wrapped<T>(T);

/// Value {0:?}
#[derive(DocDisplay)]
struct DebugValue<T: std::fmt::Debug>(T);

/// Request failed
#[derive(DocDisplay)]
#[prefix_enum_doc_attributes]
enum Issue {
    #[displaydoc("invalid request")]
    Invalid,
}

#[derive(DocDisplay)]
#[displaydoc("missing request")]
struct Missing;

fn check() {
    let _: String = Wrapped(3u8).to_string();
    let _: String = DebugValue(vec![4]).to_string();
    let _: String = Issue::Invalid.to_string();
    let _: String = Missing.to_string();
}

#[derive(displaydoc::Display)]
#[displaydoc("pair {_0}, {_1}")]
pub struct Pair<L, R>(pub L, pub R);
