#[macro_use]
extern crate pixset_derive;

pub trait PixLike: Sized {
    fn pix_order() -> Vec<Self>;
    fn get(&self) -> (f32, f32, f32, f32);
}

#[derive(PixLike)]
#[total = "16"]
pub enum Tile {
    Empty,
    Wall,
    Floor,
}

pub fn coordinates() -> (f32, f32, f32, f32) {
    Tile::Wall.get()
}
