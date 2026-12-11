use openvm_algebra_complex_macros::{complex_declare, complex_impl_field, complex_init};
use openvm_algebra_guest::{
    field::{ComplexConjugate, Field},
    IntMod,
};
use openvm_algebra_moduli_macros::{moduli_declare, moduli_init};

moduli_declare! {
    Prime { modulus = "11" },
}

moduli_init!("11");

complex_declare! {
    Extension { mod_type = Prime },
}

complex_impl_field!(Extension);

complex_init! {
    "Extension" { mod_idx = 0 },
}

pub fn field_operations(real: Prime, imaginary: Prime) -> Extension {
    let mut extension = Extension::new(real, imaginary);
    extension.double_assign();
    extension.conjugate()
}
