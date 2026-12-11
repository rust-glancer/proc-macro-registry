use resext::resext;

#[resext(alias = AppResult, include_variant = true)]
pub enum AppError {
    Io(std::io::Error),
    Failed,
}

pub fn read(path: &std::path::Path) -> AppResult<String> {
    std::fs::read_to_string(path).context("reading the input")
}
