#[derive(serde::Deserialize)]
struct Previous {
    count: u16,
}

#[derive(serde_versioning::Deserialize)]
#[versioning(previous_version = Previous)]
pub struct Current {
    pub count: u32,
}

impl TryFrom<Previous> for Current {
    type Error = std::convert::Infallible;

    fn try_from(value: Previous) -> Result<Self, Self::Error> {
        Ok(Self {
            count: value.count.into(),
        })
    }
}

fn assert_deserialize<T: for<'de> serde::Deserialize<'de>>() {}

pub fn verify() {
    assert_deserialize::<Current>();
}
