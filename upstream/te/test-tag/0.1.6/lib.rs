#[cfg(test)]
mod tests {
    #[test_tag::tag(integration, smoke)]
    #[test]
    fn sample() {
        assert_eq!(2 + 2, 4);
    }
}
