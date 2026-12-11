use nestify::nest as nested_items;

nested_items! {
    pub struct Profile {
        pub active: bool,
        pub address: pub struct Address {
            pub street: String,
        },
        pub rank: u8,
    }
}

nested_items! {
    pub struct Task {
        pub status: pub enum Status {
            Waiting,
            Ready,
        },
    }
}

nested_items! {
    pub struct Queue {
        pub empty: pub struct Empty,
    }
}

nested_items! {
    pub enum Message {
        Change(pub struct Change {
            pub value: u32,
        }),
        Clear,
    }
}

#[test]
fn generated_items_have_the_written_types() {
    let profile = Profile {
        active: true,
        address: Address {
            street: String::from("Main"),
        },
        rank: 3,
    };
    let task = Task {
        status: Status::Ready,
    };
    let queue = Queue { empty: Empty };
    let message = Message::Change(Change { value: 7 });
    assert_eq!(profile.address.street, "Main");
    assert!(matches!(task.status, Status::Ready));
    assert!(matches!(queue.empty, Empty));
    assert!(matches!(message, Message::Change(Change { value: 7 })));
}

nested_items! {
    pub struct Point {
        pub x: pub struct X { pub value: u32 },
        pub y: pub struct Y { pub value: u32 },
    }
}
