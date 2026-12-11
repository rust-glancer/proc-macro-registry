use std::path::Path;

type Error = std::io::Error;

#[fehler::throws(std::io::Error)]
pub fn read(path: &Path) -> String {
    std::fs::read_to_string(path)?
}

#[fehler::throws]
pub fn remove(path: &Path) {
    std::fs::remove_file(path)?;
}

#[fehler::throws(_)]
pub fn sum() -> u32 {
    42
}

#[fehler::throws(as Option)]
pub fn first(numbers: &[u32]) -> u32 {
    *numbers.first()?
}

pub fn use_return_types(path: &Path) -> Result<Option<u32>, Error> {
    let value: String = read(path)?;
    remove(path)?;
    Ok(first(&[value.len() as u32, sum()?]))
}

#[fehler::throws(std::io::Error)]
pub async fn async_read(path: &Path) -> String {
    read(path)?
}

pub async fn await_result(path: &Path) -> Result<String, Error> {
    async_read(path).await
}
