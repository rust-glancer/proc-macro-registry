pub trait Compiler {
    fn get_compiler(&self) -> String;
}

#[derive(mbelfmacors::Compiler)]
pub struct Binary {
    bytes: Vec<u8>,
}

#[mbelfmacors::mbmakeio(local, "cat")]
fn local_io() {}

#[mbelfmacors::mbmakeio(remote, "127.0.0.1:9000")]
fn remote_io() {}
