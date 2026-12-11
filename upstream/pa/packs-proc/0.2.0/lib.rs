use packs::*;

#[derive(packs_proc::Pack, packs_proc::Unpack)]
#[tag = 11]
pub struct Book {
    pub title: String,
    pub pages: i64,
}

#[derive(packs_proc::Pack)]
#[tag = 12]
pub struct Journal {
    #[pack(write_title)]
    #[fields = 1]
    pub title: String,
}

fn write_title<W: std::io::Write>(title: &String, writer: &mut W) -> Result<usize, EncodeError> {
    Pack::encode(title, writer)
}

#[derive(packs_proc::Pack)]
pub enum Item {
    Book(Book),
    Journal(Journal),
}
