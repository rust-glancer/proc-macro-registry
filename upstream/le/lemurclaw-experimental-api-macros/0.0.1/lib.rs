use lemurclaw_experimental_api_macros::ExperimentalApi;

pub mod experimental_api {
    pub trait ExperimentalApi {
        fn experimental_reason(&self) -> Option<&'static str>;
    }

    pub struct ExperimentalField {
        pub type_name: &'static str,
        pub field_name: &'static str,
        pub reason: &'static str,
    }

    inventory::collect!(ExperimentalField);
}

#[derive(ExperimentalApi)]
pub enum Command {
    Ready,
    #[experimental("unstable")]
    Fetch(u8),
}

#[derive(ExperimentalApi)]
pub struct Request {
    #[experimental("optional")]
    pub key: Option<u8>,
    #[experimental("test")]
    pub cache: bool,
    #[experimental(nested)]
    pub command: Command,
}

pub fn fields() -> &'static [experimental_api::ExperimentalField] {
    Request::EXPERIMENTAL_FIELDS
}
