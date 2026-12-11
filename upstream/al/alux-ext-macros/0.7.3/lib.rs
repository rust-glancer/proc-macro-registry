use alux_ext::ext;

pub struct Label(String);

#[ext(name = TextView)]
pub impl Label {
    fn text(&self) -> &str {
        &self.0
    }
}

pub trait Counter {
    fn count(&self) -> usize;
}

#[ext(name = CounterCheck)]
pub impl<This> This
where
    This: Counter + Send,
{
    fn is_empty(&self) -> bool {
        self.count() == 0
    }
}
