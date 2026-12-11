use comemo::Track;

pub struct Files(String);

#[comemo::track]
impl Files {
    pub fn read(&self, prefix: &str) -> String {
        format!("{prefix}{}", self.0)
    }
}

#[comemo::memoize(enabled = !prefix.is_empty())]
pub fn double(value: u32, prefix: &str) -> String {
    format!("{prefix}{}", value * 2)
}

pub fn check(files: &Files) -> String {
    files.track().read("prefix")
}
