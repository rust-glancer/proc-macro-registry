use openvm_algebra_guest::{moduli_macros::moduli_declare, IntMod};
use openvm_ecc_guest::weierstrass::WeierstrassPoint;
use openvm_ecc_sw_macros::{sw_declare, sw_init};

moduli_declare! {
    CurveCoord { modulus = "0x11" },
}

sw_declare! {
    ExamplePoint { mod_type = CurveCoord, b = <CurveCoord as IntMod>::ONE },
    OtherPoint {
        mod_type = CurveCoord,
        a = <CurveCoord as IntMod>::ZERO,
        b = <CurveCoord as IntMod>::ONE
    },
}

sw_init!("ExamplePoint", "OtherPoint");

pub fn coords(point: &ExamplePoint) -> (&CurveCoord, &CurveCoord) {
    (point.x(), point.y())
}
