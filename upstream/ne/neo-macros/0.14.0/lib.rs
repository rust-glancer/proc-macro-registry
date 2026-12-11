#[neo_devpack::neo_contract]
pub struct Contract;

#[neo_devpack::neo_doc]
pub struct Guide;

#[neo_devpack::neo_test]
pub fn smoke() {
    assert_eq!(Guide::documentation().len(), 35);
}
