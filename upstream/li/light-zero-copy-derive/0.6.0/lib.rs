//! Fixed fields are viewed directly, and a trailing byte vector can be sized at creation.

use light_zero_copy::{ZeroCopy, ZeroCopyEq, ZeroCopyMut};

#[derive(Debug, PartialEq, ZeroCopy, ZeroCopyMut, ZeroCopyEq)]
#[repr(C)]
pub struct Record {
    pub counter: u32,
    pub ready: bool,
    pub payload: Vec<u8>,
}

#[derive(ZeroCopy)]
#[repr(C)]
pub enum Event {
    Empty,
    Record(Record),
}

#[test]
fn reads_and_mutates_the_same_buffer() {
    use light_zero_copy::traits::{ZeroCopyAt, ZeroCopyNew};

    let mut buf = vec![0; Record::byte_len(&RecordConfig { payload: 2 }).unwrap()];
    let (mut view, rest) = Record::new_zero_copy(&mut buf, RecordConfig { payload: 2 }).unwrap();
    assert!(rest.is_empty());
    view.counter = 7.into();
    view.ready = 1;
    view.payload.copy_from_slice(&[1, 2]);

    let (view, rest) = Record::zero_copy_at(&buf).unwrap();
    assert!(rest.is_empty());
    assert!(view.ready());
    assert_eq!(
        view,
        Record {
            counter: 7,
            ready: true,
            payload: vec![1, 2]
        }
    );
    assert_eq!(Record::from(view).counter, 7);
}
