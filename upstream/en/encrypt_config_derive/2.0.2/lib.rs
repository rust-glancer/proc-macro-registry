#[derive(Default, encrypt_config::NormalSource)]
pub struct Defaults {
    pub count: u32,
}

#[derive(Default, serde::Deserialize, serde::Serialize, encrypt_config::PersistSource)]
#[source(path = "settings.json")]
pub struct Persisted {
    pub count: u32,
}

#[derive(Default, serde::Deserialize, serde::Serialize, encrypt_config::SecretSource)]
#[source(path = "secret.json", keyring_entry = "registry-witness")]
pub struct Secret {
    pub value: String,
}
