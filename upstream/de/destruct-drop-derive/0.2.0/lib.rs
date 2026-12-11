use destruct_drop::DestructDrop;

#[derive(DestructDrop)]
pub struct Pair {
    pub first: String,
    pub second: String,
}

#[derive(DestructDrop)]
pub struct Tuple(pub String, pub String);

#[derive(DestructDrop)]
pub struct Unit;
