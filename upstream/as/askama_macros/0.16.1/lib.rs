#[cfg(test)]
mod tests {
    use askama::Template as Render;

    #[derive(Render)]
    #[template(source = "Hello {{ name }}", ext = "html", escape = "none")]
    struct Greeting<'a> {
        name: &'a str,
    }

    use askama as templates;

    #[derive(Render)]
    #[template(askama = templates, source = "done", ext = "txt")]
    enum State {
        Start,
        End,
    }

    #[askama::filter_fn]
    pub fn greet(value: &str, _: &dyn askama::Values) -> askama::Result<String> {
        Ok(value.to_string())
    }

    fn default_count() -> usize {
        2
    }

    #[askama::filter_fn]
    fn repeat(
        value: &str,
        _: &dyn askama::Values,
        #[optional(default_count())] count: usize,
    ) -> askama::Result<String> {
        Ok(value.repeat(count))
    }

    #[askama::filter_fn]
    fn repeat_required(
        value: &str,
        _: &dyn askama::Values,
        count: usize,
    ) -> askama::Result<String> {
        Ok(value.repeat(count))
    }

    #[askama::filter_fn]
    fn append(value: &str, _: &dyn askama::Values, suffix: Vec<char>) -> askama::Result<String> {
        Ok(value.chars().chain(suffix).collect())
    }

    #[test]
    fn renders_templates_and_executes_filters() {
        assert_eq!(Greeting { name: "Ada" }.render().unwrap(), "Hello Ada");
        assert_eq!(Greeting { name: "Ada" }.to_string(), "Hello Ada");
        assert_eq!(State::Start.render().unwrap(), "done");
        assert_eq!(State::End.render().unwrap(), "done");
        assert_eq!(
            append::default()
                .with_suffix(vec!['!'])
                .execute("a", askama::NO_VALUES)
                .unwrap(),
            "a!"
        );
        assert_eq!(
            greet::default().execute("a", askama::NO_VALUES).unwrap(),
            "a"
        );
        assert_eq!(
            repeat::default().execute("a", askama::NO_VALUES).unwrap(),
            "aa"
        );
        assert_eq!(
            repeat::default()
                .with_count(3)
                .execute("a", askama::NO_VALUES)
                .unwrap(),
            "aaa"
        );
        assert_eq!(
            repeat_required::default()
                .with_0(3)
                .execute("a", askama::NO_VALUES)
                .unwrap(),
            "aaa"
        );
    }
}
