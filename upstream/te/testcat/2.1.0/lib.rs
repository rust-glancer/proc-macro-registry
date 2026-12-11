#[cfg(test)]
fn sample() {}

testcat::test!("calls the sample", sample);
testcat::it!("reuses the sample", sample);
