use const_gen::CompileConst;

#[derive(CompileConst)]
pub struct Config {
    pub port: u16,
    pub enabled: bool,
}

#[derive(CompileConst)]
pub enum Stage {
    Ready,
    Complete,
}

pub fn compile(config: &Config) -> String {
    config.const_val()
}

#[derive(CompileConst)]
pub struct Port(pub u16);

pub fn port_definition(port: &Port) -> (String, String) {
    (Port::const_definition("", "pub"), port.const_val())
}
