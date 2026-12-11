use macron_str::str;

pub fn examples(label: &str, number: u32) -> [String; 4] {
    [str!(), str!("item {}", number), str!(number), str!(label)]
}
