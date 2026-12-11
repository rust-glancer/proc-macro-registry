#[cfg(test)]
#[nuclei_attributes::test]
async fn adds() {
    assert_eq!(core::future::ready(2 + 3).await, 5);
}
