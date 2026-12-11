//! The middleware accepts both borrowed and owned input and decodes an owned result.

use aingle_middleware_bytes::prelude::{aingle_serial, SerializedBytes};

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize, SerializedBytes)]
pub enum Request {
    Ping,
    Lookup { id: u32 },
}

#[test]
fn both_input_forms_produce_the_same_bytes() {
    use std::convert::TryFrom;

    let request = Request::Lookup { id: 42 };
    let borrowed = SerializedBytes::try_from(&request).unwrap();
    let owned = SerializedBytes::try_from(request).unwrap();
    assert_eq!(borrowed, owned);
    assert_eq!(
        Request::try_from(owned).unwrap(),
        Request::Lookup { id: 42 }
    );
}
