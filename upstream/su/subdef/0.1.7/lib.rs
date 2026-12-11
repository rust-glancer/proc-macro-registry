use subdef::subdef;

#[subdef(derive(Clone))]
pub struct Profile {
    pub room: [_; {
        pub struct Room {
            pub number: u32,
        }
    }],
    pub friends: [Vec<_>; {
        pub struct Friend {
            pub name: String,
        }
    }],
    pub state: [Option<_>; {
        pub enum Mode {
            Quiet,
            Active,
        }
    }],
}

pub fn witness() -> Profile {
    Profile {
        room: Room { number: 2 },
        friends: vec![Friend {
            name: "Example".to_owned(),
        }],
        state: Some(Mode::Quiet),
    }
    .clone()
}
