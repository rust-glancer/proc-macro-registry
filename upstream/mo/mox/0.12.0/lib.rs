use mox::mox;

#[derive(Default)]
struct TextBuilder {
    text: String,
}

fn label() -> TextBuilder {
    TextBuilder::default()
}

impl TextBuilder {
    fn text(mut self, text: &str) -> Self {
        self.text = text.into();
        self
    }

    fn build(self) -> String {
        self.text
    }
}

pub fn message() -> String {
    mox!(<label text="Ready" />)
}
