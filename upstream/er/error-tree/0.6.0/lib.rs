error_tree::error_tree! {
    pub enum ReadError {
        Io(std::io::Error)
    }
}

pub fn check(error: std::io::Error) -> String {
    ReadError::from(error).to_string()
}
