use std::rc::Rc;

#[derive(Default, PartialEq, bounce::Atom)]
#[bounce(with_notion(Reset))]
pub struct Count(u32);

pub struct Reset;

impl bounce::WithNotion<Reset> for Count {
    fn apply(self: Rc<Self>, _: Rc<Reset>) -> Rc<Self> {
        Rc::default()
    }
}

#[derive(Default, PartialEq, bounce::Slice)]
pub struct Total(u32);

impl bounce::__vendored::yew::functional::Reducible for Total {
    type Action = u32;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        Rc::new(Self(self.0 + action))
    }
}

#[bounce::future_notion(Calculate)]
pub async fn calculate(value: &u32) -> u32 {
    value + 1
}
