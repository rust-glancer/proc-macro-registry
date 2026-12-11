pub mod generated {
    cvars::cvars! {
        #![cvars(sorted)]
        debug: bool = false,
        limit: usize = 80,
        #[cvars(skip)]
        scratch: Vec<u8> = Vec::new(),
    }
}

pub mod derive {
    #[derive(cvars::SetGet)]
    pub struct Cvars {
        pub limit: usize,
    }
}

pub mod dummy {
    #[derive(cvars::SetGetDummy)]
    pub struct Settings {
        pub limit: usize,
    }
}
