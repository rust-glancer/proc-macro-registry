pub trait StackError {
    fn debug_fmt(&self, layer: usize, buf: &mut Vec<String>);
    fn next(&self) -> Option<&dyn StackError>;
}

#[ir_arcane::stack_error(path(crate::StackError))]
#[derive(snafu::Snafu)]
pub enum Fault {
    #[snafu(display("closed connection"))]
    Closed,
}
