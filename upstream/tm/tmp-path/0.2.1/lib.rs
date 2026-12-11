use std::path::{Path, PathBuf};

#[tmp_path::tmp_path]
pub fn nested<T>(child: T) -> PathBuf
where
    T: AsRef<Path>,
{
    tmp_path.push(child);
    tmp_path
}

#[tmp_path::tmp_path]
pub async fn prepared() -> PathBuf {
    std::future::ready(()).await;
    tmp_path
}
