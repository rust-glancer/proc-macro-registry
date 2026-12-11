use interpolate_name::interpolate_name;

#[interpolate_name(debug)]
pub fn describe() {}

const _: fn() = describe_debug;

#[cfg(test)]
mod tests {
    use interpolate_name::interpolate_test;

    fn value() -> u32 {
        5
    }

    #[interpolate_test(small, value(), 5)]
    fn check(value: u32, expected: u32) {
        assert_eq!(value, expected);
    }
}
