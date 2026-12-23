use wire::{
    BorshDeserialize as Read, BorshDeserializeBounded as ReadBounded, BorshSchema as Describe,
    BorshSerialize as Write,
};

#[derive(Debug, PartialEq, Write, Read, ReadBounded, Describe)]
#[borsh(init = initialize, init_bounded = initialize_bounded)]
pub struct Packet {
    pub id: u32,
    #[borsh(skip)]
    pub derived: u32,
}

impl Packet {
    fn initialize(&mut self) {
        self.derived = self.id + 1;
    }

    fn initialize_bounded(&mut self, _budget: &mut wire::Budget) -> wire::io::Result<()> {
        self.initialize();
        Ok(())
    }
}

#[derive(Write, Read)]
#[borsh(use_discriminant = true)]
pub enum Code {
    Start = 5,
    End = 9,
}

#[test]
fn callers_can_use_the_generated_borsh_traits() {
    let packet = Packet { id: 7, derived: 0 };
    let bytes = wire::to_vec(&packet).unwrap();
    let decoded: Packet = wire::from_slice(&bytes).unwrap();
    assert_eq!(decoded, Packet { id: 7, derived: 8 });

    let mut budget = wire::Budget::from_bytes(64);
    let decoded: Packet = wire::from_slice_bounded(&bytes, &mut budget).unwrap();
    assert_eq!(decoded, Packet { id: 7, derived: 8 });
    let _: wire::schema::Declaration = <Packet as wire::BorshSchema>::declaration();
    assert_eq!(wire::to_vec(&Code::End).unwrap(), [9]);
}

#[derive(wire::BorshSerialize)]
pub struct Marker<T> {
    #[borsh(skip)]
    pub inner: T,
}

pub fn write_marker<T>(marker: &Marker<T>) -> wire::io::Result<Vec<u8>> {
    wire::to_vec(marker)
}
