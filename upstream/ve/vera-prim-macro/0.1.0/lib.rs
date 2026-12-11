extern crate self as nova_interpreter;

use vera_prim_macro::prim;

pub mod engine {
    pub mod state {
        use std::collections::HashMap;

        #[derive(Default)]
        pub struct State(HashMap<usize, u32>);
        impl State {
            pub fn value(&self, index: usize) -> u32 {
                self.0.get(&index).copied().unwrap_or_default()
            }
            pub fn clear(&mut self, index: usize) {
                self.0.remove(&index);
            }
            pub fn set(&mut self, index: usize, value: u32) {
                self.0.insert(index, value);
            }
        }
    }
}

struct Interner(Vec<String>);

impl Interner {
    fn intern(&mut self, name: &str) -> usize {
        if let Some(index) = self.0.iter().position(|entry| entry == name) {
            return index;
        }
        self.0.push(name.to_owned());
        self.0.len() - 1
    }
}

type Run = Box<dyn Fn(&mut engine::state::State, usize)>;

#[derive(Default)]
struct Builtins(Vec<Run>);

impl Builtins {
    fn add_builtin(&mut self, _conditions: Vec<usize>, run: Run) {
        self.0.push(run);
    }
}

pub fn increment(value: u32) -> u32 {
    let mut interner = Interner(Vec::new());
    let mut builtins = Builtins::default();
    prim!(perform_add, |value| { (value + 1,) }, (value,));
    let mut state = engine::state::State::default();
    let slot = interner.intern("@value");
    state.set(slot, value);
    builtins.0[0](&mut state, 0);
    state.value(slot)
}
