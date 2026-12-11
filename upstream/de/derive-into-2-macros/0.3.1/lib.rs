mod wire {
    pub struct Output {
        pub field: u32,
    }
}

#[derive(derive_into_2::Convert)]
#[convert(into(path = "wire::Output"))]
pub struct Source {
    pub field: u32,
}

pub fn convert(source: Source) -> wire::Output {
    source.into()
}
