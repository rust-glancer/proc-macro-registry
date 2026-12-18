use structstruck::strike;

strike! {
    #[structstruck::each[derive(Debug)]]
    pub struct Request {
        pub token: struct Token {
            pub value: String,
        },
    }
}

strike! {
    pub enum Value {
        Switch(enum SwitchData { On, Off }),
    }
}

pub fn token(value: String) -> Request {
    Request {
        token: Token { value },
    }
}
