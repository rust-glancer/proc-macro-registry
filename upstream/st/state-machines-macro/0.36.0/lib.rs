use state_machines::{core::GuardError, state_machine};

state_machine! {
    name: Door,
    initial: Closed,
    states: [Open, Closed],
    events: {
        open { transition: { from: Closed, to: Open } }
        close { transition: { from: Open, to: Closed } }
    }
}

pub struct Socket;
pub struct Request;

state_machine! {
    name: Transfer,
    initial: Idle,
    context: Socket,
    states: [Idle, Busy],
    events: {
        begin {
            payload: Request,
            transition: { from: Idle, to: Busy }
        }
    }
}

pub fn typed(context: &str) -> Result<Door<&str, Open>, (Door<&str, Closed>, GuardError)> {
    Door::new(context).open()
}

pub fn transfer(
    socket: Socket,
    request: Request,
) -> Result<Transfer<Busy>, (Transfer<Idle>, GuardError)> {
    Transfer::new(socket).begin(request)
}
