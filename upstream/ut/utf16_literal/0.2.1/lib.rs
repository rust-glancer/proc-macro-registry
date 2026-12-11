use utf16_literal::utf16;

pub const EMPTY: &[u16; 0] = utf16!("");
pub const TEXT: &[u16; 6] = utf16!("Foo", "\u{1234}😀");

const _: () = {
    assert!(TEXT[0] == b'F' as u16);
    assert!(TEXT[3] == 0x1234);
    assert!(TEXT[4] == 0xd83d);
    assert!(TEXT[5] == 0xde00);
};
