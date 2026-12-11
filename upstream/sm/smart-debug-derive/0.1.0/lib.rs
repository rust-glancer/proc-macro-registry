#[derive(smart_debug::SmartDebug)]
pub struct View {
    pub shown: u8,
    #[debug(skip)]
    pub secret: String,
    #[debug(skip_default)]
    pub count: u32,
}

#[derive(smart_debug::SmartDebug)]
pub struct Secret(#[debug(skip)] pub String);

#[derive(smart_debug::SmartDebug)]
pub struct Marker;
