use rustango_macros::{Form, Model, TextEnum, ViewSet, Q};

#[derive(Copy, Clone, Debug, PartialEq, Eq, TextEnum)]
pub enum State {
    #[text_enum(rename = "ready", label = "Ready to go", alias = "r")]
    Ready,
    Finished,
}

#[derive(Form)]
pub struct Signup {
    #[form(min_length = 1)]
    pub name: String,
}

#[derive(Clone, Debug, Model)]
#[rustango(table = "articles")]
pub struct Article {
    #[rustango(pk)]
    pub id: i64,
    pub title: String,
}

#[derive(ViewSet)]
#[viewset(model = Article, fields = "id, title")]
pub struct List;

pub fn where_title(title: String) -> rustango::__rt::core::WhereExpr {
    Q!(Article.title = title)
}
