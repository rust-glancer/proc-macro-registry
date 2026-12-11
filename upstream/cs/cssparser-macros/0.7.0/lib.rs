#![cfg(test)]

fn classify(byte: u32) -> u32 {
    cssparser::match_byte! {
        byte,
        b'a' | b'b' => { 1000 + value }
        b'0'..b'9' => { 2000 + value }
        value => value,
    }
}

#[test]
fn matching_keeps_the_branch_result_and_fallback_binding() {
    assert_eq!(classify(u32::from(b'b')), 1098);
    assert_eq!(classify(u32::from(b'9')), 2057);
    assert_eq!(classify(u32::from(b'+')), 43);
}
