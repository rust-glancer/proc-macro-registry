use reqt::prelude::{Pagination, PaginationRule, Query};

#[derive(Clone, Default, reqt::Pagination)]
pub struct Page {
    size: usize,
    current_page: usize,
    pagination: PaginationRule,
}

pub fn page_query() -> Query {
    let mut page = Page::default().size(25);
    page.reset();
    page.get_next_page()
}
