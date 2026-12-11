hiss_macros::noise! {
    pub Link as "MyNN" {
        -> e
        <- e, ee
    }
}

pub fn pattern_name() -> &'static str {
    <Link as hiss::noise::Pattern>::NAME
}
