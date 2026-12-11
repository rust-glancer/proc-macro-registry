use dns_common_derive::{HasDeps, Runnable};
use std::{any::TypeId, collections::HashSet};

pub type System = ();

pub trait HasDeps {
    fn deps(&self) -> HashSet<TypeId>;
}

pub trait Runnable {
    fn run(&self, system: System) -> anyhow::Result<()>;
}

pub struct Install;

impl HasDeps for Install {
    fn deps(&self) -> HashSet<TypeId> {
        HashSet::new()
    }
}

impl Runnable for Install {
    fn run(&self, _system: System) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(HasDeps, Runnable)]
pub enum Command {
    Install(Install),
    Retry { action: Install },
}
