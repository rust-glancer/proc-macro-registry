html_extractor::html_extractor! {
    pub Listing {
        pub count: usize = (text of "#count"),
        pub labels: Vec<String> = (text of ".label", collect),
    }
}
