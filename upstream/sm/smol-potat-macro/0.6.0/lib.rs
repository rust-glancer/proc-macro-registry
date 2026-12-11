#![cfg_attr(feature = "nightly-bench", feature(test))]

#[cfg(feature = "nightly-bench")]
extern crate test;

extern crate runtime as smol_potat;

#[runtime::main(threads = 3, crate = "runtime")]
async fn main() {
    std::future::ready(()).await;
}

#[cfg(test)]
#[runtime::test(crate = "runtime")]
async fn checks() {
    std::future::ready(()).await;
}

#[cfg(feature = "nightly-bench")]
#[runtime::bench(crate = "runtime")]
async fn measure() {
    std::future::ready(()).await;
}

mod plain {
    #[runtime::main]
    async fn main() -> std::io::Result<()> {
        std::future::ready(Ok(())).await
    }

    pub fn call_main() -> std::io::Result<()> {
        main()
    }
}
