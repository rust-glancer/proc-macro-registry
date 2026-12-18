use pocket_prover::Construct;

#[derive(pocket_prover_derive::Construct)]
pub struct Bits<T = ()> {
    prefix: T,
    left: u64,
    right: u64,
}

pub fn verify() {
    let values = Bits::<()>::construct(&[2, 3]);
    let Bits {
        prefix,
        left,
        right,
    } = values;
    let _: () = prefix;
    assert_eq!((left, right), (2, 3));
}
