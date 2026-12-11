use representation::ElementRepr;

pub mod arithmetics {
    pub fn adc(a: u64, b: u64, carry: &mut u64) -> u64 {
        let result = u128::from(a) + u128::from(b) + u128::from(*carry);
        *carry = (result >> 64) as u64;
        result as u64
    }

    pub fn sbb(a: u64, b: u64, borrow: &mut u64) -> u64 {
        let result = i128::from(a) - i128::from(b) - i128::from(*borrow);
        *borrow = u64::from(result < 0);
        result as u64
    }

    pub fn mac_with_carry(a: u64, b: u64, c: u64, carry: &mut u64) -> u64 {
        let result = u128::from(a) + u128::from(b) * u128::from(c) + u128::from(*carry);
        *carry = (result >> 64) as u64;
        result as u64
    }
}

pub mod representation {
    pub trait IntoWnaf {
        fn wnaf(&self, window: u32) -> Vec<i64>;
    }

    pub trait ElementRepr: Sized {
        const NUM_LIMBS: usize;
        fn is_odd(&self) -> bool;
        fn is_even(&self) -> bool;
        fn is_zero(&self) -> bool;
        fn shr(&mut self, shift: u32);
        fn div2(&mut self);
        fn mul2(&mut self);
        fn shl(&mut self, shift: u32);
        fn num_bits(&self) -> u32;
        fn add_nocarry(&mut self, other: &Self);
        fn sub_noborrow(&mut self, other: &Self);
        fn mont_mul_assign(&mut self, other: &Self, modulus: &Self, mont_inv: u64);
        fn mont_square(&mut self, modulus: &Self, mont_inv: u64);
        fn into_normal_repr(&self, modulus: &Self, mont_inv: u64) -> Self;
    }
}

#[derive(eth_pairings_repr_derive::ElementRepresentation)]
#[NumberOfLimbs = "4"]
pub struct Field(pub FieldRepr);

pub fn from_word(value: u64) -> [u64; 4] {
    FieldRepr::from(value).0
}
