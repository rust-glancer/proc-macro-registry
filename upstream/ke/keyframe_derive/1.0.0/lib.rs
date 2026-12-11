use keyframe_derive::CanTween;

#[derive(CanTween)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(CanTween)]
pub struct Track(pub f32);

#[derive(CanTween)]
pub struct Position(pub f32, pub f32, pub f32);

pub fn midpoint(from: Position, to: Position) -> Position {
    <Position as keyframe::CanTween>::ease(from, to, 0.5f32)
}
