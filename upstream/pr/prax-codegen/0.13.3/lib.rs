use prax_codegen::{count, find_first, find_many};

pub struct UserAccessor;

impl UserAccessor {
    fn count(&self) -> usize {
        0
    }

    fn find_many(&self) -> Page {
        Page
    }

    fn find_first(&self) -> Option<u64> {
        None
    }
}

pub struct Page;

impl Page {
    fn skip(self, _skip: usize) -> Self {
        self
    }

    fn take(self, _take: usize) -> Self {
        self
    }
}

pub fn simple_queries(user: UserAccessor) -> (usize, Page, Option<u64>) {
    let total = count!(user, {});
    let page = find_many!(user, { skip: 1, take: 4 });
    let first = find_first!(User on user, {});
    (total, page, first)
}
