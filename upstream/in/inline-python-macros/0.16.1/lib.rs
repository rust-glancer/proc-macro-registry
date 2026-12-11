use inline_python::{Context, python};

pub fn captured_context(initial: i32) -> Context {
    python! {
        next_value = 'initial + 1
    }
}

pub fn evaluate() {
    python! {
        print(42)
    };
}
