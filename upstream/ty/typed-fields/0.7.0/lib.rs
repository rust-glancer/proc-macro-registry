typed_fields::name!(
    #[derive(Default)]
    Login
);
typed_fields::number!(Rank);
typed_fields::number!(Revision, u64);
typed_fields::path!(CachePath);
typed_fields::secret!(Token);
typed_fields::ulid!(RequestId);
typed_fields::url!(Endpoint);
typed_fields::uuid!(SessionId);

pub fn label(name: &Login) -> &str {
    name.get()
}

pub fn revision(value: u64) -> u64 {
    Revision::new(value).get()
}

pub fn rank(value: i64) -> i64 {
    Rank::from(value).get()
}

pub fn path(value: &CachePath) -> &std::path::Path {
    value.get()
}

pub fn expose(value: &Token) -> &str {
    value.expose()
}

pub fn request_id(value: &str) -> Result<RequestId, ulid::DecodeError> {
    value.try_into()
}

pub fn endpoint(value: &str) -> Result<Endpoint, url::ParseError> {
    value.try_into()
}

pub fn session_id(value: String) -> Result<SessionId, uuid::Error> {
    value.try_into()
}
