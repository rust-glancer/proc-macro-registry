pub use bake as engine;

#[derive(bake::Options)]
pub struct Group {
    pub path: Option<String>,
}

#[derive(bake::Options)]
#[bake(runtime = crate::engine)]
pub struct Recipe {
    #[bake(default = initial(), help = "maximum units")]
    pub limit: u32,
    #[bake(flatten)]
    pub nested: Group,
}

fn initial() -> u32 {
    2
}

#[bake::task(runtime = crate::engine, name = "build", builtin, output)]
pub fn build(#[bake(flatten)] recipe: Recipe) -> bake::Result<u32> {
    Ok(recipe.limit)
}

pub fn descriptor() -> bake::Task {
    build_task()
}
