ascent::ascent_source! {
    example:
    relation item(u32);
    item(1);
}

ascent::ascent! {
    pub struct Sequential;
    include_source!(example);
}

ascent::ascent_par! {
    pub struct Parallel;
    relation count(u32);
    count(1);
}

pub fn sequential() -> Vec<(u32,)> {
    ascent::ascent_run! {
        relation values(u32);
        values(1);
    }
    .values
}

pub fn parallel() -> usize {
    ascent::ascent_run_par! {
        relation values(u32);
        values(1);
    }
    .values
    .len()
}
