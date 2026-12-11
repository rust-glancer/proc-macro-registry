use gcmodule::Trace;

#[derive(Trace)]
pub struct Node<T: Trace> {
    pub value: T,
    #[trace(skip)]
    pub index: usize,
}

#[derive(Trace)]
pub struct Wrapped<T: Trace>(pub T);

#[derive(Trace)]
pub struct Ignored(#[trace(skip)] pub std::path::PathBuf);
