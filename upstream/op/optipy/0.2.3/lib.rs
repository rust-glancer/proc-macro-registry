use optipy::strip_pyo3;

#[strip_pyo3]
#[pyclass]
#[derive(Clone)]
pub struct Label {
    #[pyo3(get)]
    pub text: String,
}

#[strip_pyo3(only_stubs)]
pub struct Color(#[gen_stub(override_type)] pub u32);

#[strip_pyo3]
pub enum Theme {
    #[pyo3(name = "light")]
    Light = 1,
    Dark = 2,
}
