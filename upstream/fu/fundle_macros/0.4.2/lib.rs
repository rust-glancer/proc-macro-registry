#[fundle::bundle]
pub struct App {
    pub service: Service,
}

#[derive(Clone)]
pub struct Service;

#[fundle::deps]
pub struct Dependencies {
    pub service: Service,
}

#[fundle::newtype]
pub struct Name(String);

pub fn build_dependencies() -> Dependencies {
    let app = App::builder().service(|_| Service).build();
    Dependencies::from(app)
}

pub fn wrap_name(value: Box<String>) -> Name {
    Name::from(value)
}
