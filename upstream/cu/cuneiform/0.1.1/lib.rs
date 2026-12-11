use cuneiform::{boundary_size, cuneiform};

#[cuneiform(force = 32)]
pub struct Fixed(pub u8);

#[cuneiform(hermetic = false slab = "powerpc_mpc8xx")]
pub struct Slab(pub u8);

#[boundary_size]
type Original = ();
