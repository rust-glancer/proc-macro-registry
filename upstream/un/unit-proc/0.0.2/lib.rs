use const_frac::Frac;
use physical_quantity::{Dim, Unit};
use unit_proc::{dim, unit};

pub mod quantities {
    pub use const_frac::Frac;
    pub use physical_quantity::{Dim, Unit};
    pub use typenum;
}

pub type Area = dim!("m2");
pub type Mass = dim!("kg", quantities);

pub fn centimeter() -> Unit<Frac, dim!("cm")> {
    unit!("cm")
}

pub fn second() -> Unit<f64, dim!("s")> {
    unit!("s", quantities, f64)
}
