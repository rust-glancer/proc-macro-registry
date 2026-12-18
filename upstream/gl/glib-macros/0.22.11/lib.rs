use glib::prelude::*;
use glib::subclass::prelude::*;
use glib::translate::IntoGlib;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, glib::ErrorDomain)]
#[error_domain(name = "app-error")]
pub enum AppError {
    Invalid,
}

#[derive(Clone, Copy, glib::Enum)]
#[enum_type(name = "AppMode")]
pub enum Mode {
    #[enum_value(name = "Text", nick = "text")]
    PlainText,
}

#[derive(Clone, glib::Boxed)]
#[boxed_type(name = "AppData", nullable)]
pub struct Data(pub String);

#[derive(Clone, glib::SharedBoxed)]
#[shared_boxed_type(name = "AppShared")]
pub struct Shared(pub Rc<String>);

#[derive(glib::Variant)]
pub struct Snapshot {
    pub visible: bool,
}

#[derive(glib::ValueDelegate)]
pub struct Title(pub String);

pub mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Object)]
    pub struct Fields {
        #[property(get, set)]
        count: Cell<i32>,
        #[property(get, set, nullable)]
        nickname: std::cell::RefCell<Option<String>>,
    }

    #[glib::derived_properties]
    impl ObjectImpl for Fields {
        fn properties() -> &'static [glib::ParamSpec] {
            Self::derived_properties()
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Fields {
        const NAME: &'static str = "WitnessObject";
        type Type = super::Object;
    }
}

glib::wrapper! {
    pub struct Object(ObjectSubclass<imp::Fields>);
}

pub fn properties(object: &Object) -> i32 {
    object.set_count(2);
    object.set_nickname(Some("name"));
    object.set_nickname(None::<&str>);
    object.count()
}

pub fn types(
    data: Data,
    title: Title,
    snapshot: Snapshot,
) -> (glib::Value, glib::Value, glib::Variant, i32) {
    (
        data.into(),
        title.into(),
        snapshot.to_variant(),
        Mode::PlainText.into_glib(),
    )
}

pub const BYTES: &[u8; 5] = glib::cstr_bytes!("name");

pub fn wrapped_callbacks(name: String) -> (glib::RustClosure, glib::RustClosure, impl Fn() -> u32) {
    let callback = glib::closure!(
        #[strong]
        name,
        move || { name.len() as u32 }
    );
    let local = glib::closure_local!(|name: String| { name.len() as u32 });
    let cloned = glib::clone!(
        #[strong]
        name,
        move || { name.len() as u32 }
    );
    (callback, local, cloned)
}

#[cfg(test)]
#[glib::async_test]
async fn works() {
    std::future::ready(()).await;
}

#[derive(glib::Downgrade)]
pub struct Handle(pub Rc<String>);

pub fn weak_handle(handle: &Handle) -> Option<Handle> {
    use glib::clone::{Downgrade, Upgrade};
    handle.downgrade().upgrade()
}

#[glib::flags(name = "WitnessFlags")]
pub enum Access {
    Read = 1,
    Write = 2,
}

pub fn flags() -> Access {
    Access::Read | Access::Write
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct WitnessInterface {
    parent: glib::gobject_ffi::GTypeInterface,
}

unsafe impl InterfaceStruct for WitnessInterface {
    type Type = InterfaceImpl;
}

pub enum InterfaceImpl {}

#[glib::object_interface]
impl ObjectInterface for InterfaceImpl {
    const NAME: &'static str = "WitnessInterface";
    type Interface = WitnessInterface;
}

mod details {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Details, ext_trait)]
    pub struct Fields {
        #[property(get = Self::calculate, type = i32)]
        total: std::marker::PhantomData<i32>,
    }

    impl Fields {
        fn calculate(&self) -> i32 {
            42
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Fields {}

    #[glib::object_subclass]
    impl ObjectSubclass for Fields {
        const NAME: &'static str = "WitnessDetails";
        type Type = super::Details;
    }
}

glib::wrapper! {
    pub struct Details(ObjectSubclass<details::Fields>);
}

pub fn total<T: details::DetailsPropertiesExt>(details: &T) -> i32 {
    details.total()
}
