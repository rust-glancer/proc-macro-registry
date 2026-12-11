use announce::{announce as mark, define_repeater as make_repeater, signature_only as signature};

#[mark]
pub struct Sample {
    pub value: u32,
}

make_repeater!(crate::__repeater);

macro_rules! receive_signature {
    (@announce_format "2" [receive_signature!] compute! => [] { $item:item }) => {
        $item
    };
}

signature! {
    [signature!, receive_signature!]
    compute! => [] { pub fn compute() -> u32 { 7 } }
}

#[announce::__private::remove]
const DISCARDED: () = missing_on_purpose!();

#[test]
fn announcement_traits_and_forwarded_signatures_are_available() {
    fn assert_announced<T: announce::Announce>() {}
    assert_announced::<Sample>();
    let _: __repeater::__AnnounceProbe<7> = __repeater::__AnnounceProbe;
    let _: fn() -> u32 = compute;
}
