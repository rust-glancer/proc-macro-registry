refinery::embed_migrations!();

mod alternate {
    refinery::embed_migrations!("migrations");
}

pub fn embedded_runners() -> [refinery::Runner; 2] {
    [migrations::runner(), alternate::migrations::runner()]
}
