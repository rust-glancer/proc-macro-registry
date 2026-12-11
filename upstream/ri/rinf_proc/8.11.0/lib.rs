#[derive(rinf::SignalPiece, serde::Serialize, serde::Deserialize)]
pub struct Position(pub u32, pub i32);

#[derive(rinf::RustSignal, serde::Serialize)]
pub struct Update(pub Position);

#[derive(rinf::RustSignalBinary, serde::Serialize)]
pub struct SendImage(pub u32);

#[derive(rinf::DartSignal, serde::Deserialize)]
pub struct Request(pub u32);

#[derive(rinf::DartSignalBinary, serde::Deserialize)]
pub struct ReceiveImage(pub u32);
