use humphrey_json::{FromJson, IntoJson};

#[derive(FromJson, IntoJson)]
pub struct Reading {
    #[rename = "temperature"]
    pub temp: i32,
    pub unit: String,
}

#[derive(FromJson, IntoJson)]
pub enum Side {
    Left,
    #[rename = "R"]
    Right,
}

#[derive(FromJson, IntoJson)]
pub struct ReadingTuple(pub i32, pub String);
