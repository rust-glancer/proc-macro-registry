tokel::stream! {
    pub struct [< My Record >]:concatenate {
        pub id: u32,
    }
}

#[tokel::attribute(doc = "A record.")]
pub struct Documented;
