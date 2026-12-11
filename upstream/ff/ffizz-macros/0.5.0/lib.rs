ffizz_header::snippet! {
    #[ffizz(name = "intro", order = 50)]
    #[doc = "Header introduction"]
}

pub fn snippet() -> &'static ffizz_header::HeaderItem {
    &FFIZZ_HDR__intro
}
