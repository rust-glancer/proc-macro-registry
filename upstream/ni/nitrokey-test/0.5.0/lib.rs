#[nitrokey_test::test(pro)]
fn verifies_model(model: nitrokey::Model) {
    assert_eq!(model, nitrokey::Model::Pro);
}
