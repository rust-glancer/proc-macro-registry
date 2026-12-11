use ume::ume;

pub fn interpolate(name: &str) -> String {
    ume!(Hello #name).to_string()
}
