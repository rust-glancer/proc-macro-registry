#[derive(Debug, laporan::IntoReport)]
pub struct Issue<T>(pub T);

impl<T: core::fmt::Display> core::fmt::Display for Issue<T> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl<T: core::fmt::Debug + core::fmt::Display> core::error::Error for Issue<T> {}

pub fn report() -> laporan::Report {
    Issue("bad input").into()
}
