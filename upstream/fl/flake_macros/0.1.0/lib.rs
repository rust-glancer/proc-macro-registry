#[flake::flake(skip_taskbar = true, "Editor")]
async fn main() {}

pub fn entrypoint() -> fn() -> flake::prelude::FlakeResult {
    main
}
