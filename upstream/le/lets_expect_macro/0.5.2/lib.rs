use lets_expect::lets_expect;

fn total() -> u32 {
    4
}

lets_expect! {
    #method
    expect(total()) as sum {
        to check { equal(4), not_equal(5) }
    }
}

pub fn check() -> Result<(), lets_expect::TestFailure> {
    expect_sum::to_check()
}
