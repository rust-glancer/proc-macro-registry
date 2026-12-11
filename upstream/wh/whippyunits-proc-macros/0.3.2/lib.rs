use whippyunits::dimension_traits::define_generic_dimension;
use whippyunits::{qty, quantity, unit, value};

define_generic_dimension!(Area, L ^ 2);

pub type Speed = unit!(m / s);
pub type Milliseconds = qty!(ms);

pub fn exercise() -> (qty!(m ^ 2), i16) {
    let area = quantity!(5.0, m ^ 2);
    let distance = quantity!(1, m, i16);
    (area, value!(distance, mm, i16))
}
