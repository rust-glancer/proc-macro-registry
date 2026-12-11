use aegir::Node;

pub fn add_constants() {
    let left = aegir::meta::Constant::<f64>(1.0);
    let right = aegir::meta::Constant::<f64>(2.0);
    let _ = aegir_compile::aegir!(left + right);
}
