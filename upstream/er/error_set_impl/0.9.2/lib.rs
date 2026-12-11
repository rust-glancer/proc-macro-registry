pub mod error_set {
    ::error_set::error_set! {
        Problem := {
            Missing,
            Io(std::io::Error),
            #[display("field {name}")]
            Bad { name: String },
        }
    }

    ::error_set::error_set! {
        struct ServerError { code: u16 }
    }
}

pub mod caller {
    ::error_set::error_set_part! {
        Problem := {
            Missing,
            Io(std::io::Error),
            #[display("field {name}")]
            Bad { name: String },
        }
    }

    ::error_set::error_set_part! {
        struct ServerError { code: u16 }
    }

    pub fn problem(name: String) -> impl std::error::Error {
        Problem::Bad { name }
    }

    pub fn describe(error: ServerError) -> String {
        error.to_string()
    }
}
