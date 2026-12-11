use remove_macro_call::remove_macro_call;

#[remove_macro_call]
wrapper! {
    pub struct Task;

    impl Task {
        pub fn name() -> &'static str {
            "task"
        }
    }
}

pub fn task_name() -> &'static str {
    Task::name()
}
