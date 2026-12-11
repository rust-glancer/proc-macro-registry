use ve_tos_generic::{BucketSetter, FromRefAndDisplay};

#[derive(BucketSetter, Default)]
pub struct Bucket {
    bucket: String,
}

#[derive(Clone, FromRefAndDisplay)]
pub enum Shape {
    Triangle,
}

impl Shape {
    fn as_str(&self) -> &str {
        "triangle"
    }
}

pub fn exercise() -> (String, String) {
    let mut bucket = Bucket::new("first");
    bucket.set_bucket("second");
    let shape = Shape::from(&Shape::Triangle);
    (bucket.bucket().to_owned(), shape.to_string())
}
