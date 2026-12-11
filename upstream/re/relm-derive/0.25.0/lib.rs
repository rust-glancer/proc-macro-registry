use relm::{DisplayVariant, IntoOption};
use relm_derive::Msg;

#[derive(Msg)]
pub enum Command<T>
where
    T: Clone,
{
    Exit,
    Read(T),
    Write { value: T },
}

pub fn identify_and_wrap(command: Command<String>) -> (&'static str, Option<Command<String>>) {
    (command.display_variant(), command.into_option())
}
