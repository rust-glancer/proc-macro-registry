use std::pin::Pin;

#[cxx_qt::bridge(namespace = "example")]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qproperty(i32, count)]
        type Object = super::ObjectRust;
    }
}

#[derive(Default)]
pub struct ObjectRust {
    count: i32,
}

pub fn set_count(mut object: Pin<&mut ffi::Object>, count: i32) -> i32 {
    object.as_mut().set_count(count);
    *object.count()
}

pub fn initialize() {
    cxx_qt::init_crate!(demo);
    cxx_qt::init_qml_module!("org.example.demo");
}
