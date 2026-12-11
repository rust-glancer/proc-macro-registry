#![allow(dead_code)]

use delegate::delegate as forward;

struct Inner(Vec<u8>);

impl Inner {
    fn get(&self, index: usize) -> u8 {
        self.0[index]
    }

    fn len(&self) -> u32 {
        self.0.len() as u32
    }

    fn push(&mut self, value: u8) {
        self.0.push(value);
    }

    async fn fetch(&self, index: usize) -> u8 {
        self.0[index]
    }
}

struct Wrapper {
    inner: Inner,
}

impl Wrapper {
    forward! {
        to self.inner {
            #[call(get)]
            pub fn at(&self, index: usize) -> u8;
        }
    }

    forward! {
        to self.inner {
            #[into]
            pub fn len(&self) -> u64;
        }
    }

    forward! {
        to self.inner {
            pub fn push(&mut self, value: u8);
        }
    }

    forward! {
        to self.inner {
            pub async fn fetch(&self, index: usize) -> u8;
        }
    }
}

fn check(mut wrapper: Wrapper) {
    let _: u8 = wrapper.at(0);
    let _: u64 = wrapper.len();
    wrapper.push(3);
    let _: impl std::future::Future<Output = u8> = wrapper.fetch(0);
}

pub struct Queue(Vec<u32>);

impl Queue {
    fn current_mut(&mut self) -> &mut Vec<u32> {
        &mut self.0
    }

    delegate::delegate! {
        to self.current_mut() {
            pub fn push(&mut self, value: u32);
        }
    }
}
