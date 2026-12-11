#![allow(dead_code)]

use derive_error::Error;

#[derive(Debug, Error)]
enum Fault {
    /// Preparation failed.
    Preparation,
    Io(std::io::Error),
    #[error(non_std, no_from, msg_embedded)]
    Message {
        content: String,
    },
}

fn check() {
    let _: Fault = std::io::Error::other("disk").into();
    let _: String = Fault::Preparation.to_string();
    let _: Option<&dyn std::error::Error> = std::error::Error::cause(&Fault::Message {
        content: "detail".to_string(),
    });
}
