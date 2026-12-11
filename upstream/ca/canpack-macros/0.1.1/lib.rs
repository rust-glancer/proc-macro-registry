canpack::export! {
    pub fn ping() -> u32 {
        1
    }

    #[canpack(update, rename = "bump")]
    pub async fn change(value: u32) -> u32 {
        value + 1
    }
}
