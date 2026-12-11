use smodel::smodel;

smodel! {
    type Arena = ModelArena;

    pub struct Node {
        let value: u32 = 0;

        pub fn Node(value: u32) {
            super();
            self.set_value(value);
        }

        pub fn number(&self) -> u32 {
            self.value()
        }
    }
}
