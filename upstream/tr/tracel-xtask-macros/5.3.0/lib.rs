#[tracel_xtask_macros::declare_targets]
pub enum CommandTarget {
    Staging,
}

#[tracel_xtask_macros::extend_targets]
pub enum ExtendedTarget {
    #[alias(Workspace)]
    Backend,
    Frontend,
}
