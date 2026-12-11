mod scoped {
    use public::public;

    #[public]
    struct Header {
        code: u32,
    }

    #[public(super)]
    union Word {
        bits: u32,
    }
}

pub fn value() -> u32 {
    scoped::Header { code: 3 }.code
}
