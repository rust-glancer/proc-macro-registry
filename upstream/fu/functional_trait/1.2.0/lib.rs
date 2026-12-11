use functional_trait::functional_trait;

#[functional_trait]
pub trait Convert<T> {
    fn convert(&self, value: T) -> String;
}

#[functional_trait]
pub trait Increment {
    fn increment(&mut self, amount: u32);
}

#[functional_trait]
pub trait Finalize {
    fn finalize(self) -> String;
}

#[functional_trait]
pub trait Borrow {
    fn borrow<'a>(&self, text: &'a str) -> &'a str;
}

pub fn examples() {
    let convert = |value: u32| value.to_string();
    let _ = convert.convert(7);

    let mut total = 0;
    let mut increment = |amount| total += amount;
    increment.increment(2);

    let text = String::from("ready");
    let finalize = move || text;
    let _ = finalize.finalize();

    fn identity(text: &str) -> &str {
        text
    }
    let _ = identity.borrow("ready");
}
