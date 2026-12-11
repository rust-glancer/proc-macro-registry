use tokenize_dir::tokenize_dir;

tokenize_dir!("fixture"; "-", "_");

pub fn files() -> &'static [&'static str] {
    FILE_PATHS
}

pub fn all_fixture_indices() -> &'static [usize] {
    _fixture::DIR
}
