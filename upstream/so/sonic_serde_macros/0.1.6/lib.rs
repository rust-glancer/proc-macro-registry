use sonic_serde_object::SonicSerdeObject;

pub fn verify() {
    let value = SonicSerdeObject::from(42_u32);
    assert_eq!(value.as_u32().unwrap(), 42);
    let bytes = SonicSerdeObject::from(vec![1_u8]);
    assert_eq!(bytes.as_vecu8().unwrap(), vec![1_u8]);
    let mut map = SonicSerdeObject::new_map();
    map.insert("value", value);
    assert!(map.is_map());
}
