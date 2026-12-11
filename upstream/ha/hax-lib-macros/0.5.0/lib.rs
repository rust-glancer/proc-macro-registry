#[hax_lib::requires(count < 8)]
#[hax_lib::ensures(|value| value >= count)]
#[hax_lib::ensures_ref(|value| *value >= count)]
#[hax_lib::decreases(count)]
pub fn count_down(mut count: u8) -> u8 {
    let initial = count;
    while count > 0 {
        hax_lib::loop_invariant!(count <= initial);
        hax_lib::loop_decreases!(count);
        count -= 1;
    }
    initial
}

#[hax_lib::attributes]
pub struct Bounds {
    #[refine(value > 0)]
    pub value: u32,
}

#[hax_lib::lemma]
pub fn reflexive(value: u8) -> Proof<{ value == value }> {}

pub fn integer() -> hax_lib::Int {
    hax_lib::int!(42)
}

pub fn backend_expression() {
    hax_lib::fstar!("()");
}

pub fn backend_proposition() -> hax_lib::Prop {
    hax_lib::fstar::prop!("True")
}
