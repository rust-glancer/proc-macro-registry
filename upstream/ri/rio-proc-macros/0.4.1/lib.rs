use rio_proc_macros::generate_state_changes;

enum State {
    Ground,
    Escape,
}

enum Action {
    Ignore,
    Print,
}

const fn pack(state: State, action: Action) -> u8 {
    state as u8 | ((action as u8) << 4)
}

generate_state_changes!(table, {
    Ground {
        0x20..=0x7e => (Ground, Print),
        0x1b => (Escape, Ignore),
    },
});

pub const TRANSITIONS: [[u8; 256]; 13] = table();
