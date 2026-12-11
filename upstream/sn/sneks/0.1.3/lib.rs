use sneks::SimpleSnakeNames;

#[derive(SimpleSnakeNames)]
pub enum Status<T> {
    NotReady,
    Ready(T),
}

pub fn status_name(status: &Status<u8>) -> &'static str {
    status.name()
}
