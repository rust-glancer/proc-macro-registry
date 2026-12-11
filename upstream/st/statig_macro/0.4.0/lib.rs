#![allow(dead_code)]

use statig::prelude::*;

enum Event {
    Tick,
}

struct Device;

#[state_machine(initial = "State::on()", before_dispatch = "record")]
impl Device {
    #[state(superstate = "root", entry_action = "begin")]
    fn on(event: &Event) -> Outcome<State> {
        match event {
            Event::Tick => Outcome::Handled,
        }
    }

    #[superstate(exit_action = "stop")]
    fn root(event: &Event) -> Outcome<State> {
        match event {
            Event::Tick => Outcome::Handled,
        }
    }

    #[action]
    fn begin(&mut self) {}

    #[action]
    fn stop(&mut self) {}
}

fn record(_: &mut Device, _: StateOrSuperstate<'_, State, Superstate>, _: &Event) {}
