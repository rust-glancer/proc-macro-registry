#[derive(bubbletea::Model)]
pub struct Counter {
    #[state]
    pub count: u32,
}

impl Counter {
    fn init(&self) -> Option<bubbletea::Cmd> {
        None
    }

    fn update(&mut self, _: bubbletea::Message) -> Option<bubbletea::Cmd> {
        self.count += 1;
        None
    }

    fn view(&self) -> String {
        self.count.to_string()
    }
}
