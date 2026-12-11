mod internal {
    #[best_macros::public_struct]
    #[derive(Debug)]
    struct Record {
        count: u32,
        pub(super) title: String,
    }

    #[best_macros::public_struct]
    struct Container<T: Clone = u32> {
        value: T,
    }
}

pub fn new_record() -> internal::Record {
    internal::Record {
        count: 5,
        title: String::from("sample"),
    }
}

pub fn container() -> internal::Container {
    internal::Container { value: 7 }
}
