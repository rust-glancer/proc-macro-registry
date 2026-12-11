use nast_world::LayerValue;

#[derive(Clone, Copy, Default, PartialEq, LayerValue)]
pub enum Tile {
    #[default]
    Empty,
    Wall,
}

#[derive(Clone, Copy, Default, PartialEq, LayerValue)]
pub struct Cell<T>(pub T)
where
    T: Copy + Default + PartialEq + Send + Sync + 'static;

pub fn typed<T: LayerValue>(value: T) -> T {
    value
}

pub fn tile() -> Cell<Tile> {
    typed(Cell(Tile::Wall))
}
