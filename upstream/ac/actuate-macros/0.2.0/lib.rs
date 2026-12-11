use actuate::data::{Data, data};

#[derive(Data)]
pub struct Title {
    pub value: &'static str,
}

#[data]
pub trait Panel: Data {
    fn title(&self) -> &str;
}

pub fn accepts_data<T: Data>() {}

pub fn type_checks() {
    accepts_data::<Title>();
    accepts_data::<Box<dyn Panel>>();
}
