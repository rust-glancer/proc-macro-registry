use tuirealm::{
    command::{Cmd, CmdResult},
    component::Component,
    props::{AttrValue, Attribute, QueryResult},
    ratatui::{Frame, layout::Rect},
    state::State,
};

pub struct Leaf;

impl Component for Leaf {
    fn view(&mut self, _: &mut Frame, _: Rect) {}

    fn query<'a>(&'a self, _: Attribute) -> Option<QueryResult<'a>> {
        None
    }

    fn attr(&mut self, _: Attribute, _: AttrValue) {}

    fn state(&self) -> State {
        State::None
    }

    fn perform(&mut self, _: Cmd) -> CmdResult {
        CmdResult::NoChange
    }
}

#[derive(Component)]
pub struct Wrapper {
    #[component]
    pub input: Leaf,
}

#[derive(tuirealm_derive::Component)]
pub struct Tuple(pub Leaf);

pub fn state(wrapper: &Wrapper) -> State {
    wrapper.state()
}

#[derive(Component)]
pub struct OffsetTuple(pub u8, #[component] pub Leaf);

pub fn tuple_state(wrapper: &OffsetTuple) -> State {
    wrapper.state()
}
