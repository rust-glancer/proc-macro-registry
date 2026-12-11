use std::error::Error;
use std::io;

use try_catch::catch;

pub fn typed(path: &str) -> Result<String, Box<dyn Error>> {
    catch! {
        try { std::fs::read_to_string(path)? }
        catch _error: io::Error { String::new() }
    }
}

pub fn wildcard(path: &str) -> String {
    catch! {
        try { std::fs::read_to_string(path)? }
        catch error { error.to_string() }
    }
}

pub async fn awaited(
    future: impl std::future::Future<Output = Result<String, io::Error>>,
) -> String {
    catch! {
        try { future.await? }
        catch error { error.to_string() }
    }
}
