use simple_impl::{
    CompositeShell, CompositeSubCommand, ShellCommand, SimpleBuilder, SimpleImpl, SimpleShell,
    SimpleShellMode, SimpleSubCommand,
};

#[derive(Default, SimpleBuilder)]
pub struct Values {
    verbose: bool,
}

#[derive(Default, SimpleImpl)]
#[shell(cmd = "show")]
pub struct Display {
    #[shell(flag = "--brief")]
    brief: bool,
}

#[derive(SimpleShell)]
#[shell(cmd = "show")]
pub struct Status {
    #[shell(flag = "--brief")]
    brief: bool,
}

#[derive(SimpleShellMode)]
pub enum Style {
    #[shell(flag = "--brief")]
    Brief,
}

#[derive(Clone, Debug, Default, SimpleSubCommand)]
#[subcommand(segment = "list")]
pub struct List {
    #[arg(flag = "--brief")]
    brief: bool,
}

#[derive(Clone, Debug, Default, CompositeSubCommand)]
#[subcommand(segment = "items")]
#[composite(command = "list", ty = List)]
pub struct Items;

#[derive(CompositeShell)]
#[shell(program = "show")]
#[composite(surface = "items", ty = Items)]
pub struct Show;

pub fn render() -> String {
    Display::new().brief().build()
}

#[derive(Default, simple_impl_derive::SimpleBuilder)]
pub struct ModeBuilder {
    #[builder(push)]
    items: Vec<String>,
    #[builder(set)]
    enabled: bool,
}

pub fn configured() -> ModeBuilder {
    ModeBuilder::new().items("one").enabled(true)
}
