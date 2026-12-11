pub struct Store;

#[facile::facade(visibility = pub)]
impl Label for Store {
    type Name = String;

    fn label(&self) -> Self::Name {
        "Store".into()
    }

    #[facade(default)]
    fn is_ready(&self) -> bool {
        true
    }
}
