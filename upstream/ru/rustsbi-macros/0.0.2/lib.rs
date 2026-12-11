struct Environment;

impl rustsbi::EnvInfo for Environment {
    fn mvendorid(&self) -> usize {
        0
    }

    fn marchid(&self) -> usize {
        0
    }

    fn mimpid(&self) -> usize {
        0
    }
}

#[derive(rustsbi::RustSBI)]
pub struct Machine {
    #[rustsbi(env_info)]
    metadata: Environment,
    #[rustsbi(skip)]
    pub name: &'static str,
}
