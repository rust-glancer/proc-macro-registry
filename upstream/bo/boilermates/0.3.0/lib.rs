#[boilermates::boilermates("ProfileCopy")]
#[derive(Clone)]
pub struct Profile {
    pub id: u64,
    label: String,
}

#[boilermates::boilermates("Summary")]
pub struct Record {
    /// Stable record key.
    pub key: u64,
    #[boilermates(only_in_self)]
    /// Internal record details.
    internal: String,
}
