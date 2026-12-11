#[derive(macon::Builder)]
#[builder(mode = Result)]
pub struct Request {
    #[builder(Into = !)]
    pub remaining: u8,
    pub annotation: Option<String>,
}

#[derive(macon::Builder)]
#[builder(mode = Panic)]
pub struct Status {
    pub available: bool,
}

pub struct ApiKey(String);

#[derive(macon::Builder)]
pub struct Client {
    pub key: ApiKey,
}

pub fn examples() -> Result<(Request, Status, Client), String> {
    let request = Request::builder().remaining(1).annotation_none().build()?;
    let status = Status::builder().available(true).build();
    let client = Client::builder().key(ApiKey(String::from("local"))).build();
    Ok((request, status, client))
}
