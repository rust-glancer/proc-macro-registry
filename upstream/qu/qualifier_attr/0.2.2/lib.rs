#[qualifier_attr::qualifiers(pub, const)]
fn answer() -> u8 {
    42
}

#[qualifier_attr::mod_qualifiers(pub)]
mod details {
    #[qualifier_attr::struct_qualifiers(pub)]
    struct Record<T> {
        pub value: T,
    }

    #[qualifier_attr::fn_qualifiers(pub)]
    const fn create() -> Record<u8> {
        Record {
            value: super::answer(),
        }
    }
}

#[qualifier_attr::qualifiers(pub, extern "C")]
fn foreign_answer() -> u8 {
    answer()
}
