pub fn build(value: &str) {
    let _ = shopify_api::graphql!(
        "query Echo($text: String!) { ping(text: $text) }",
        text = (value),
    );
    let _ = shopify_api::input!(EchoInput { text: (value) });
}
