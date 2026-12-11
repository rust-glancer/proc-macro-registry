#[derive(staticfilemap::StaticFileMap)]
#[files("payload.txt")]
struct Resources;

pub fn payload() -> Option<&'static [u8]> {
    Resources::get("payload.txt")
}
