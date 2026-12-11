#[callback_trait::callback_trait]
pub trait Callback {
    fn invoke(&self, label: &str, value: i32) -> bool;
}

#[callback_trait::callback_trait]
pub trait Task {
    async fn execute(&self, amount: u32) -> String;
}

#[callback_trait::callback_trait(?Send)]
pub trait LocalTask {
    async fn run(&self, value: u32) -> u32;
}

pub async fn use_local_callback(value: std::rc::Rc<u32>) -> u32 {
    let callback = move |amount| {
        let value = std::rc::Rc::clone(&value);
        async move { amount + *value }
    };
    callback.run(7).await
}
