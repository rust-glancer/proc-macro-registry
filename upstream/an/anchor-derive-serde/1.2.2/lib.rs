#![cfg(test)]

use anchor_lang::{AnchorDeserialize, AnchorSerialize, prelude::borsh};

#[derive(AnchorSerialize)]
struct Packet {
    #[borsh(serialize_with = "write_count")]
    count: u32,
    #[borsh(skip)]
    _cached: u8,
}

fn write_count<W: borsh::io::Write>(count: &u32, writer: &mut W) -> borsh::io::Result<()> {
    count.serialize(writer)
}

#[derive(AnchorDeserialize)]
#[borsh(use_discriminant = false)]
enum Flag {
    Off = 1,
    On = 3,
}

#[test]
fn anchor_derives_use_the_borsh_traits() {
    let packet = Packet {
        count: 4,
        _cached: 7,
    };
    assert_eq!(borsh::to_vec(&packet).unwrap(), [4, 0, 0, 0]);
    assert!(matches!(Flag::try_from_slice(&[1]).unwrap(), Flag::On));
}

#[cfg(not(feature = "check-lazy"))]
mod callback {
    use super::*;

    #[derive(AnchorDeserialize)]
    #[borsh(init = initialize)]
    struct Counter {
        #[borsh(deserialize_with = "read_count")]
        count: u32,
    }

    impl Counter {
        fn initialize(&mut self) {
            self.count += 1;
        }
    }

    fn read_count<R: borsh::io::Read>(reader: &mut R) -> borsh::io::Result<u32> {
        u32::deserialize_reader(reader)
    }

    #[test]
    fn deserialization_resolves_both_callbacks() {
        assert_eq!(Counter::try_from_slice(&[4, 0, 0, 0]).unwrap().count, 5);
    }
}

#[cfg(feature = "check-lazy")]
mod lazy {
    use super::*;
    use anchor_lang::__private::Lazy;

    #[derive(AnchorDeserialize)]
    struct Cache(u32);

    #[test]
    fn deserialization_supplies_lazy_size() {
        assert!(<Cache as Lazy>::SIZED);
        assert!(<Flag as Lazy>::SIZED);
        assert_eq!(<Cache as Lazy>::size_of(&[0, 0, 0, 0]), 4);
    }
}
