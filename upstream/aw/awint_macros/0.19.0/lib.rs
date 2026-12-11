use awint::awi::{awi, extawi, inlawi, inlawi_ty, Awi, Bits, ExtAwi, InlAwi};

pub type Word = inlawi_ty!(32);

pub fn zero_word() -> Word {
    inlawi!(zero: ..32)
}

pub fn max_unsigned() -> Awi {
    awi!(umax: ..32)
}

pub fn zero_byte() -> ExtAwi {
    extawi!(zero: ..8)
}
