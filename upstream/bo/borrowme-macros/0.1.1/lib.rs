use borrowme::borrowme;

#[borrowme(name = Stored)]
#[owned_attr(derive(Clone))]
pub struct Reading<'input> {
    pub title: &'input str,
    pub sequence: u16,
}

#[borrowme]
pub struct MutableReading<'input> {
    pub text: &'input mut str,
}

pub fn store(reading: Reading<'_>) -> Stored {
    borrowme::to_owned(reading)
}

pub fn recover(reading: &Stored) -> Reading<'_> {
    borrowme::borrow(reading)
}

pub fn recover_mut(reading: &mut OwnedMutableReading) -> MutableReading<'_> {
    borrowme::borrow_mut(reading)
}
