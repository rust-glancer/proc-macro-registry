use statecraft_fsm::fsm;

#[fsm(initial = Idle)]
impl Worker {
    type Context = u32;

    #[on(state = Idle, event = Start, next = Running)]
    async fn start(&mut self) {
        self.context += 1;
    }
}
