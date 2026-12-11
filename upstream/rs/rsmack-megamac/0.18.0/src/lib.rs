use rsmack_megamac::megamac;

mod impls {
    pub mod forward;
    pub mod greeting;
}

megamac!(kind = Func, name = greeting);
megamac!(kind = Attr, name = forward, receiver = ItemFn);
