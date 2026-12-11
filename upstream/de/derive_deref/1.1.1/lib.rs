#![allow(dead_code)]

use core::marker::PhantomData;
use derive_deref::{Deref, DerefMut};

#[derive(Deref, DerefMut)]
struct Wrap<T, M>(T, PhantomData<M>)
where
    T: Copy;

#[derive(Deref)]
struct Text<'a> {
    data: &'a str,
}

#[derive(Deref, DerefMut)]
struct Bytes<'a> {
    data: &'a mut [u8],
    marker: PhantomData<()>,
}

fn check(data: &mut [u8]) {
    let mut owned = Wrap::<u8, ()>(2, PhantomData);
    *owned = 7;
    let _ = Text { data: "hello" }.len();
    let mut bytes = Bytes {
        data,
        marker: PhantomData,
    };
    bytes[0] = *owned;
}
