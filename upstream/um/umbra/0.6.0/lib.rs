use umbra::optional;

#[optional(derives = [Debug, Default], visibility = pub)]
#[derive(Default)]
pub struct User {
    enabled: bool,
}

#[optional(derives = [Debug, Default], attrs = [allow(dead_code)], visibility = pub)]
#[derive(Default)]
pub struct Client {
    pub host: String,
    timeout: Option<u32>,
    #[nested]
    user: User,
}

pub fn make_client(options: OptionalClient) -> Client {
    options.into()
}
