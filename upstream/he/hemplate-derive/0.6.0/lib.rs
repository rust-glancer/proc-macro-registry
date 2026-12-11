use hemplate::Hemplate;

#[derive(Hemplate)]
#[hemplate = "cards"]
pub struct Greeting {
    pub name: String,
}

#[derive(Hemplate)]
pub enum Page {
    Greeting(Greeting),
}
