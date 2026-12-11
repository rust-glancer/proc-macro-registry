#[amper_mac::GET("/items")]
pub fn items() {
    "items"
}

#[amper_mac::POST("/items")]
pub fn add() {
    "created"
}

#[amper_mac::SERVER]
pub fn run() {
    Ok(())
}
