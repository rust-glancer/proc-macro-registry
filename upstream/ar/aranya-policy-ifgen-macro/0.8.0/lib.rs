pub struct Interface;

#[aranya_policy_ifgen::macros::action(interface = Interface)]
pub struct Update {
    pub id: i64,
}

#[aranya_policy_ifgen::macros::effect]
pub struct Changed {
    pub id: i64,
}

#[aranya_policy_ifgen::macros::effect]
pub struct Deleted {
    pub id: i64,
}

#[aranya_policy_ifgen::macros::effects]
pub enum Updates {
    Changed(Changed),
    Deleted(Deleted),
}

#[aranya_policy_ifgen::macros::value]
pub struct Row {
    pub id: i64,
}

#[aranya_policy_ifgen::macros::value]
pub enum State {
    Ready = 7,
    Done = 9,
}
