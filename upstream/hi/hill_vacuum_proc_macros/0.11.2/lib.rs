use hill_vacuum_proc_macros::{meshes_indexes, EnumFromUsize, EnumIter, EnumSize};

#[derive(EnumFromUsize, EnumIter, EnumSize)]
pub enum Compass {
    North,
    East,
    South,
}

meshes_indexes!(TRIANGLES, 3);

pub fn sizes() -> (usize, usize, usize) {
    (Compass::SIZE, Compass::iter().len(), MAX_MESH_TRIANGLES)
}
