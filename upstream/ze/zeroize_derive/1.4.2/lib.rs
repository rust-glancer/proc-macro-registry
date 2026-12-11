use zeroize::{Zeroize, Zeroize as Erase, ZeroizeOnDrop as EraseOnDrop};

pub struct Label;

#[derive(Erase)]
pub struct Secret {
    pub bytes: [u8; 32],
    #[zeroize(skip)]
    pub label: Label,
}

#[derive(Erase)]
#[zeroize(drop)]
pub enum LegacySecret {
    Bytes([u8; 32]),
    #[zeroize(skip)]
    Label(Label),
}

#[derive(Erase)]
#[zeroize(bound = "")]
pub struct BoundedSecret<T>(pub T)
where
    T: Zeroize;

#[derive(Erase)]
pub struct Skipped<T>(#[zeroize(skip)] pub T);

#[derive(EraseOnDrop)]
pub enum DropSecret<T>
where
    T: Zeroize,
{
    Clear(T),
    #[zeroize(skip)]
    Label(Label),
}

pub fn check_derives(bytes: [u8; 32]) {
    let mut secret = Secret {
        bytes,
        label: Label,
    };
    secret.zeroize();
    LegacySecret::Bytes(bytes).zeroize();
    BoundedSecret(bytes).zeroize();
    Skipped(Label).zeroize();

    fn has_marker<T: zeroize::ZeroizeOnDrop>() {}
    has_marker::<DropSecret<[u8; 32]>>();
}

#[cfg(feature = "check-negative")]
fn legacy_drop_does_not_add_the_marker() {
    fn has_marker<T: zeroize::ZeroizeOnDrop>() {}
    has_marker::<LegacySecret>(); // expected-error E0277
}

#[derive(zeroize::Zeroize)]
pub struct Buffer<const N: usize> {
    pub secret: [u8; N],
}
