use tree_type::{dir_type, file_type, tree_type};

file_type!(ConfigFile);
dir_type!(CacheDir);
tree_type! { Folder {} }

pub fn check() -> std::io::Result<(ConfigFile, CacheDir, Folder)> {
    Ok((
        ConfigFile::new("settings.toml")?,
        CacheDir::new("cache")?,
        Folder::new("workspace")?,
    ))
}
