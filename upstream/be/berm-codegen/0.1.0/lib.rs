berm_codegen::hosts! {
    namespace = "demo";
    mod math {
        fn increment(value: u32) -> u32;
        fn reset() -> u16;
    }
}

pub fn increment() -> berm::Syscall {
    math::increment(|_, value| async move { Ok(value + 1) })
}
