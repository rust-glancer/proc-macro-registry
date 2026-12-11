use former::Former;

fn default_count() -> u32 {
    5
}

#[derive(Former)]
pub struct Options {
    pub name: String,
    #[former(default = default_count())]
    #[scalar(name = limit)]
    pub count: u32,
    pub extra: Option<String>,
}

pub fn example() -> Options {
    Options::former()
        .name("test")
        .limit(2u32)
        .extra("field")
        .form()
}
