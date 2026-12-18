#![allow(dead_code)]

struct Custom;

impl Custom {
    fn new() -> actix_rt::SystemRunner {
        actix_rt::System::new()
    }
}

#[actix_rt::main]
async fn value() -> usize {
    std::future::ready(42).await
}

#[actix_macros::main(System = "crate::Custom")]
async fn supplied(value: usize) -> usize {
    std::future::ready(value).await
}

fn public_signatures() -> (usize, usize) {
    (value(), supplied(42))
}

#[actix_rt::test(system = "crate::Custom")]
async fn custom_system() {
    std::future::ready(()).await;
}

#[actix_rt::test]
#[test]
async fn explicit_test() {
    std::future::ready(()).await;
}

#[actix_rt::main]
async fn generic<T>(value: T) -> T {
    std::future::ready(value).await
}

const _: fn(u32) -> u32 = generic::<u32>;

#[actix_rt::main]
async fn choose<'a, T: Copy, const N: usize>(values: &'a [T; N]) -> &'a T
where
    T: Send,
{
    &values[0]
}

const _: fn(&[u8; 2]) -> &u8 = choose::<u8, 2>;
