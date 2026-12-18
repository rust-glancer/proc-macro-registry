use fi_night::{fsm, transition_handler};

fsm!(Connection<u32> [Waiting on Start => Running on Stop => Finished]);

transition_handler!(Waiting on Start for Connection {
    *data += 1;
});

transition_handler!(Running on Stop for Connection {});

pub fn transition() -> (ConnectionStates, u32) {
    let mut connection = Connection::new(Waiting, 0);
    connection.signal(&Start);
    (*connection.state(), *connection.data())
}
