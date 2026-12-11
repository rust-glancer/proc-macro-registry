use iodeser::IoDeSer;

#[derive(io_deser::IoDeSer)]
pub struct Ready;

#[derive(io_deser::IoDeSer)]
pub struct Target {
    #[io_ignore]
    hidden: u8,
    #[io_name("location")]
    pub name: String,
}
