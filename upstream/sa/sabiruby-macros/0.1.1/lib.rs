#[derive(sabiruby::RubyClass)]
#[ruby(name = "Hero")]
pub struct Player {
    hp: i64,
}

#[sabiruby::ruby_methods]
impl Player {
    pub fn new(hp: i64) -> Self {
        Self { hp }
    }

    #[ruby(name = "health")]
    pub fn hp(&self) -> i64 {
        self.hp
    }
}
