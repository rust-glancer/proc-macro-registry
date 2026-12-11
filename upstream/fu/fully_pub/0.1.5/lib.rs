use fully_pub::fully_pub;

#[fully_pub]
struct User {
    name: String,
    #[fully_pub(exclude)]
    secret: u64,
}

pub fn reveal(name: String) -> User {
    User { name, secret: 0 }
}

#[fully_pub]
struct Identity(String, #[fully_pub(exclude)] pub(crate) u64);
