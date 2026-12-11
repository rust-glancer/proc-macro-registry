extern crate alloc;

hyperlight_component_macro::guest_bindgen! {
    inline: "package demo:bindings; interface sample { ping: func(); } world app { export sample; }"
}

pub fn register<T: Guest>() {
    hyperlight_guest_init::<T>();
}
