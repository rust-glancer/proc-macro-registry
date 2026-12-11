use microtype::Microtype;

microtype::microtype! {
    #[derive(Clone, Debug)]
    pub String {
        Id,
        #[derive(Default)]
        Name,
    }
}

pub fn convert(value: Id) -> Name {
    value.convert()
}
