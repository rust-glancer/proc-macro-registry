use report::{log, report};

#[log("processed {}", count)]
pub fn process(count: usize) -> usize {
    count + 1
}

#[report]
pub fn grouped(count: usize) {
    #[report("processed {}", count)]
    {
        let _ = count + 1;
    }
}
