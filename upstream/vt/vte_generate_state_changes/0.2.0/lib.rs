use vte_generate_state_changes::generate_state_changes;

enum State {
    Ground,
    Escape,
}

enum Action {
    Ignore,
    Print,
}

const fn pack(state: State, action: Action) -> u8 {
    ((state as u8) << 4) | action as u8
}

generate_state_changes!(generate, {
    Ground {
        0x20..=0x7f => (Ground, Print),
        27 => (Escape, Ignore),
    },
    Escape {
        91 => (Ground, Ignore),
    },
});

pub const TABLE: [[u8; 256]; 13] = generate();
