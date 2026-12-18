use comemo::Track;

pub struct Files(String);

#[comemo::track]
impl Files {
    pub fn read(&self, prefix: &str) -> String {
        format!("{prefix}{}", self.0)
    }
}

#[comemo::memoize(enabled = !prefix.is_empty())]
pub fn double(value: u32, prefix: &str) -> String {
    format!("{prefix}{}", value * 2)
}

pub fn check(files: &Files) -> String {
    files.track().read("prefix")
}

#[comemo::track]
pub trait World: Send + Sync {
    fn main(&self) -> u32;
    fn file(&self, id: u32) -> &str;
}

pub struct Context<'a> {
    pub key: &'a str,
}

#[comemo::track]
impl<'a> Context<'a> {
    pub fn check(&self, key: &str) -> bool {
        self.key == key
    }
}

pub struct Sink(Vec<String>);

#[comemo::track]
impl Sink {
    pub fn warn(&mut self, message: String) {
        self.0.push(message);
    }
}

#[derive(Hash)]
pub struct Recorder(String);

impl Recorder {
    fn ready(&self) -> bool {
        !self.0.is_empty()
    }

    #[comemo::memoize(enabled = self.ready())]
    pub fn record(&self, mut sink: comemo::TrackedMut<Sink>) {
        sink.warn(self.0.clone());
    }
}

#[comemo::memoize]
pub fn eval(source: &str, mut args: Vec<String>) -> usize {
    args.push(source.to_owned());
    args.len()
}

pub fn use_views(world: &dyn World, ctx: &Context<'_>, sink: &mut Sink) {
    let main = world.track().main();
    let key = world.track().file(main).to_owned();
    if ctx.track().check(&key) {
        sink.track_mut().warn(key);
    }
}
