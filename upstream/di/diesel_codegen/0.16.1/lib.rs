use diesel_codegen::Queryable;

#[derive(Queryable)]
pub struct Post {
    pub id: i32,
    pub title: String,
}

#[derive(Queryable)]
pub struct Count(pub i64);

#[derive(Queryable)]
pub struct Entry<T>(pub T);
