use bean_macro::container;

pub struct Logger;
pub struct Cache;

container!(Services { Logger, Cache });

pub fn borrowed() -> &'static Services {
    Services::borrow()
}
