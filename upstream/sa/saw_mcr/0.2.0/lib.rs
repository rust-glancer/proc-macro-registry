use saw::{GET, POST, SERVER};

#[GET("/status")]
pub fn status() -> String {
    "ok".to_owned()
}

#[POST("/records")]
pub fn records(body: String) -> String {
    body
}

#[SERVER]
pub fn start() -> std::io::Result<()> {
    Ok(())
}
