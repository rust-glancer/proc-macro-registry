use bee_common_derive::{SecretDebug, SecretDisplay, SecretDrop};
use zeroize::Zeroize;

#[derive(SecretDebug, SecretDisplay, SecretDrop)]
pub struct Secret([u8; 8]);

impl Zeroize for Secret {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}
