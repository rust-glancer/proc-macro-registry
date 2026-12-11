#[derive(reqwest_scraper::FromCssSelector)]
#[selector(path = "article")]
pub struct Article {
    #[selector(path = "h1", text)]
    pub heading: Option<String>,
}

#[derive(reqwest_scraper::FromXPath)]
pub struct Page {
    #[xpath(path = "//title/text()")]
    pub title: Option<String>,
}
