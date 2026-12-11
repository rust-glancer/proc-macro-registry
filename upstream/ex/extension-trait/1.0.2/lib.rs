#[extension_trait::extension_trait]
pub impl StringExt for str {
    type Output = String;
    const DEFAULT_REPEAT: usize = 2;

    fn extended(&self, width: usize) -> Self::Output {
        self.repeat(width)
    }
}

pub fn exercise(input: &str) -> String {
    input.extended(2)
}

#[extension_trait::extension_trait]
pub impl BufferExt for String {
    fn add(&mut self, value: &str) {
        self.push_str(value);
    }
}
