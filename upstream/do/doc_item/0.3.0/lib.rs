#[doc_item::docbox(content = "Long example", class = "unstable")]
#[doc_item::short_docbox(class = "unstable", content = "Example")]
pub fn example() -> u32 {
    1
}

#[doc_item::since(content = "1.41.0")]
pub fn with_capacity(capacity: usize) -> Vec<u8> {
    Vec::with_capacity(capacity)
}
